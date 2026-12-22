//! The Create page's "Transcribe audio" mode: record from the microphone or import a file, see
//! the cost and balance, buy minutes, send the audio to the community server and follow the job.
//! The state and the rules are in `create::transcribe`; this drives them and draws them.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, sync_channel};
use std::time::{Duration, Instant};

use community_proto::credits::{Credits, JobState};
use devices::mic::{AudioTap, MicStatus};
use neothesia_core::design::colors;

use crate::community::client::ClientError;
use crate::community::server_url::server_url;
use crate::community::{Op, Request, Response};
use crate::context::Context;
use crate::create::doc::EditDoc;
use crate::create::take::Metre;
use crate::create::transcribe::{
    IMPORT_BPM, JobFile, TranscribeState, cost_minutes, disabled_reason, new_upload_id, notes_to_take,
    prepare_audio, recording_full, start_retryable, truncate_recording,
};
use crate::gfx::prelude::*;
use crate::scene::community::nickname_form::NicknameForm;
use crate::scene::community::{DialogAction, nickname_dialog};
use crate::scene::community::user_message;
use crate::scene::courses::ui::{self, rgb};
use crate::scene::ply_fonts;

const POLL_EVERY: Duration = Duration::from_secs(2);
const CREDITS_EVERY: Duration = Duration::from_secs(10);
pub const UNAVAILABLE: &str = "AI transcription isn't available on this server";
/// Blocks of microphone audio waiting for the page; more are dropped (and counted).
const TAP_BLOCKS: usize = 512;

/// Audio resampled and encoded on a thread: its seconds and the WAV, or why not.
type Prepared = Receiver<Result<(f32, Vec<u8>), String>>;

pub struct TranscribePanel {
    state: TranscribeState,
    credits: Option<Credits>,
    last_credits: Option<Instant>,
    credits_in_flight: bool,
    packs_open: bool,
    nickname: Option<NicknameForm>,
    /// The nickname dialog was cancelled: it stays closed until the player leaves and returns.
    declined: bool,
    job: Option<JobFile>,
    last_poll: Instant,
    polling: bool,
    tap: Arc<AudioTap>,
    audio_rx: Option<Receiver<(Vec<f32>, u32)>>,
    recorded: Vec<f32>,
    rate: u32,
    prepare: Option<Prepared>,
    message: Option<String>,
    dir: Option<PathBuf>,
    resumed: bool,
    /// What the page last saw of the app, for the state card.
    mic_ready: bool,
    mic_level: f32,
    has_account: bool,
    /// The audio being prepared comes from an imported file, not from the microphone.
    importing: bool,
    /// Name of the imported file; `None` for a microphone recording.
    file: Option<String>,
}

/// True when a saved job is waiting for the player to come back to it.
pub fn has_saved_job(dir: Option<&std::path::Path>) -> bool {
    server_url().is_some() && dir.is_some_and(|d| JobFile::load(d).is_some())
}

impl TranscribePanel {
    pub fn new(ctx: &Context, dir: Option<PathBuf>) -> Self {
        Self::with_tap(ctx.midi_input.mic_tap(), dir)
    }

    pub(super) fn with_tap(tap: Arc<AudioTap>, dir: Option<PathBuf>) -> Self {
        Self {
            state: TranscribeState::Idle,
            credits: None,
            last_credits: None,
            credits_in_flight: false,
            packs_open: false,
            nickname: None,
            declined: false,
            job: None,
            last_poll: Instant::now(),
            polling: false,
            tap,
            audio_rx: None,
            recorded: Vec::new(),
            rate: 0,
            prepare: None,
            message: None,
            dir,
            resumed: false,
            mic_ready: false,
            mic_level: 0.0,
            has_account: false,
            importing: false,
            file: None,
        }
    }

    /// Seconds of microphone audio recorded so far.
    pub(super) fn recorded_secs(&self) -> f32 {
        self.recorded.len() as f32 / self.rate.max(1) as f32
    }

    pub(super) fn mic_ready(&self) -> bool {
        self.mic_ready
    }

    /// The microphone meter fill, 0 to 1.
    pub(super) fn mic_level(&self) -> f32 {
        self.mic_level
    }

    pub(super) fn importing(&self) -> bool {
        self.importing
    }

    /// What the audio is called: the imported file's name, or "Recording".
    pub(super) fn audio_name(&self) -> String {
        self.file.clone().unwrap_or_else(|| "Recording".to_string())
    }

    #[cfg(test)]
    pub(super) fn set_for_test(&mut self, credits: Option<Credits>, declined: bool, mic_ready: bool) {
        self.credits = credits;
        self.declined = declined;
        self.mic_ready = mic_ready;
    }

    /// The nickname dialog was declined and there is still no account.
    pub(super) fn needs_account(&self) -> bool {
        self.declined && !self.has_account
    }

    /// Whole minutes left, once a balance answer has arrived.
    pub(super) fn balance_minutes(&self) -> Option<u32> {
        self.credits.as_ref().map(|c| (c.balance_secs.max(0) / 60) as u32)
    }

    /// The landing's "Buy minutes": the Transcribe page opens with the packs showing.
    pub(super) fn open_packs(&mut self) {
        self.packs_open = true;
    }

    /// On the landing: ask for the balance once (when an account exists) and take its answer.
    /// Nothing else of the panel runs there, and no other answer is taken.
    pub fn update_balance(&mut self, ctx: &mut Context) {
        if server_url().is_none() {
            return;
        }
        let answers = ctx
            .community
            .poll_where(|r| matches!(r, Response::Credits(_) | Response::Failed { op: Op::TranscribeCredits, .. }));
        for r in answers {
            self.apply(r);
        }
        if Self::has_account(ctx) && !self.credits_in_flight && self.last_credits.is_none() {
            self.credits_in_flight = true;
            self.last_credits = Some(Instant::now());
            ctx.community.submit(Request::Credits);
        }
    }

    /// Stop listening to the microphone (leaving the page, or stopping the recording).
    pub fn stop_listening(&mut self) {
        self.tap.detach();
        self.audio_rx = None;
    }

    /// Back to the Record page: an unfinished recording is dropped, a running job carries on.
    pub fn leave(&mut self) {
        self.stop_listening();
        self.declined = false;
        if matches!(self.state, TranscribeState::Recording) {
            self.state.reset();
        }
    }

    fn has_account(ctx: &Context) -> bool {
        ctx.community.account.is_some() || ctx.community.has_key
    }

    /// Per-frame work: take the worker's answers, drain the microphone, poll the job. Returns the
    /// notes to open when a job finishes.
    pub fn update(&mut self, ctx: &mut Context) -> Option<EditDoc> {
        server_url()?;
        self.mic_ready = matches!(ctx.midi_input.microphone_status(), MicStatus::Running);
        self.mic_level = super::record::mic_meter(ctx.midi_input.microphone_level_db());
        self.has_account = Self::has_account(ctx);
        self.drain_audio();
        self.drain_prepare();
        let now = Instant::now();
        let mut opened = None;

        let answers = ctx.community.poll_where(|r| {
            r.is_transcribe()
                || matches!(r, Response::Failed { op: Op::Account, .. })
        });
        for r in answers {
            if let Some(doc) = self.apply(r) {
                opened = Some(doc);
            }
        }

        if !Self::has_account(ctx) {
            if !self.declined {
                self.nickname.get_or_insert_with(NicknameForm::new);
            }
            return opened;
        }
        self.nickname = None;

        if !self.resumed {
            self.resumed = true;
            if let Some(job) = self.dir.as_deref().and_then(JobFile::load) {
                if job.id.is_empty() {
                    // The answer to the upload was lost: send the saved audio again; the upload
                    // id makes the server hand back the first job instead of charging twice.
                    self.job = Some(job);
                    self.state = TranscribeState::Uploading;
                    self.resend_upload(ctx);
                } else {
                    self.state = TranscribeState::Queued(0);
                    self.job = Some(job);
                }
            }
        }
        if !self.credits_in_flight && self.last_credits.is_none_or(|t| now.duration_since(t) >= CREDITS_EVERY) {
            self.credits_in_flight = true;
            self.last_credits = Some(now);
            ctx.community.submit(Request::Credits);
        }
        if self.state.in_flight()
            && !self.polling
            && now.duration_since(self.last_poll) >= POLL_EVERY
            && let Some(job) = &self.job
        {
            self.polling = true;
            self.last_poll = now;
            ctx.community.submit(Request::JobState(job.id.clone()));
        }
        opened
    }

    fn resend_upload(&mut self, ctx: &mut Context) {
        let (Some(job), Some(dir)) = (&self.job, &self.dir) else { return };
        ctx.community.submit(Request::ResumeTranscription {
            upload_id: job.upload_id.clone(),
            path: JobFile::audio_path(dir),
        });
    }

    fn apply(&mut self, response: Response) -> Option<EditDoc> {
        match response {
            Response::Credits(c) => {
                self.credits_in_flight = false;
                self.credits = Some(c);
            }
            Response::CheckoutUrl(url) if !url.starts_with("https://") => {
                self.message = Some("The server sent a checkout address that is not safe to open".to_string());
            }
            Response::CheckoutUrl(url) => match webbrowser::open(&url) {
                Ok(()) => {
                    self.message = Some("The checkout opened in your browser".to_string());
                    // Look for the new balance soon.
                    self.last_credits = None;
                }
                Err(_) => self.message = Some("Could not open your browser".to_string()),
            },
            Response::JobStarted(created) => {
                let upload_id = self.job.as_ref().map(|j| j.upload_id.clone()).unwrap_or_default();
                let job = JobFile { id: created.id, upload_id, started_at: unix_now() };
                if let Some(dir) = &self.dir {
                    job.save(dir);
                    let _ = std::fs::remove_file(JobFile::audio_path(dir));
                }
                self.job = Some(job);
                self.state.created(created.position);
            }
            Response::Job { state, .. } => {
                self.polling = false;
                let finished = self.state.job_state(&state);
                if !self.state.in_flight() {
                    self.last_credits = None;
                }
                match state {
                    JobState::Done { notes } if finished => {
                        self.forget_job();
                        let notes = notes_to_take(&notes);
                        if notes.is_empty() {
                            self.state.failed("No notes were found in the audio".to_string());
                        } else {
                            self.state.reset();
                            return Some(EditDoc {
                                notes,
                                bpm: IMPORT_BPM,
                                metre: Metre::FourFour,
                                ..EditDoc::default()
                            });
                        }
                    }
                    JobState::Failed { .. } => self.forget_job(),
                    _ => {}
                }
            }
            Response::Failed { op: Op::Account, error } => {
                if let Some(form) = &mut self.nickname {
                    form.apply_error(&error);
                }
            }
            Response::Failed { op, error } => self.on_error(op, &error),
            _ => {}
        }
        None
    }

    /// Each failure belongs to the request that made it, so a failed balance refresh can never
    /// be taken for a failed upload (or the other way round).
    fn on_error(&mut self, op: Op, error: &ClientError) {
        let text = user_message(error);
        match op {
            Op::TranscribeCredits => self.credits_in_flight = false,
            Op::TranscribeStart => {
                if start_retryable(error) && self.job.as_ref().is_some_and(|j| j.id.is_empty()) {
                    // Keep the saved audio and upload id: Try again cannot charge twice.
                    self.state.failed(text);
                } else {
                    self.forget_job();
                    self.state.failed(text);
                }
            }
            Op::TranscribeJob => {
                self.polling = false;
                // A job the server no longer knows is over; no answer is retried at the next poll.
                if matches!(error, ClientError::Api(e) if e.code == community_proto::api::ApiErrorCode::NotFound) {
                    self.forget_job();
                    self.state.failed("The server no longer has this transcription".to_string());
                }
            }
            _ => self.message = Some(text),
        }
    }

    fn forget_job(&mut self) {
        self.job = None;
        if let Some(dir) = &self.dir {
            JobFile::clear(dir);
        }
    }

    fn drain_audio(&mut self) {
        let Some(rx) = &self.audio_rx else { return };
        while let Ok((block, rate)) = rx.try_recv() {
            self.rate = rate;
            self.recorded.extend_from_slice(&block);
        }
        if recording_full(self.recorded.len(), self.rate) {
            self.message = Some("Recordings stop after 10 minutes".to_string());
            self.stop_recording();
        }
    }

    fn drain_prepare(&mut self) {
        let Some(rx) = &self.prepare else { return };
        match rx.try_recv() {
            Ok(result) => {
                self.prepare = None;
                self.importing = false;
                self.state.prepared(result);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.prepare = None;
                self.importing = false;
                self.state.prepared(Err("Could not read that file".to_string()));
            }
        }
    }

    fn start_recording(&mut self) {
        let (tx, rx) = sync_channel(TAP_BLOCKS);
        self.recorded.clear();
        self.file = None;
        self.tap.attach(tx);
        self.audio_rx = Some(rx);
        self.state.start_recording();
        self.message = None;
    }

    fn stop_recording(&mut self) {
        self.drain_audio_final();
        self.stop_listening();
        let mut samples = std::mem::take(&mut self.recorded);
        let rate = self.rate;
        // Exactly 10 minutes at most, so what auto-stopped is always uploadable.
        truncate_recording(&mut samples, rate);
        self.state.start_preparing();
        self.importing = false;
        let (tx, rx) = std::sync::mpsc::channel();
        self.prepare = Some(rx);
        // Resampling and encoding minutes of audio never run on the frame thread.
        let spawned = std::thread::Builder::new().name("audio-prepare".into()).spawn(move || {
            let _ = tx.send(prepare_audio(&samples, rate));
        });
        if spawned.is_err() {
            self.prepare = None;
            self.state.prepared(Err("Could not prepare the audio".to_string()));
        }
    }

    fn drain_audio_final(&mut self) {
        if let Some(rx) = &self.audio_rx {
            while let Ok((block, rate)) = rx.try_recv() {
                self.rate = rate;
                self.recorded.extend_from_slice(&block);
            }
        }
    }

    /// Ask for a file, then decode it on a thread.
    fn import_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Audio", &["mp3", "wav", "flac", "ogg"])
            .pick_file()
        else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.prepare = Some(rx);
        self.importing = true;
        self.file = path.file_name().map(|n| n.to_string_lossy().into_owned());
        self.state.start_preparing();
        self.message = None;
        let spawned = std::thread::Builder::new().name("audio-import".into()).spawn(move || {
            let result = (|| {
                let bytes = std::fs::read(&path).map_err(|_| "Could not read that file".to_string())?;
                let ext = path.extension().and_then(|e| e.to_str()).map(str::to_lowercase);
                let samples = neothesia_ai::audio::decode_to_16k_mono(&bytes, ext.as_deref())
                    .map_err(|_| "That audio file could not be decoded".to_string())?;
                prepare_audio(&samples, community_proto::wav::SAMPLE_RATE)
            })();
            let _ = tx.send(result);
        });
        if spawned.is_err() {
            self.prepare = None;
            self.importing = false;
            self.state.prepared(Err("Could not read that file".to_string()));
        }
    }

    /// The nickname dialog, when an account is needed. Drawn last so it sits over the page.
    pub fn render_dialogs(&mut self, ctx: &mut Context) {
        let Some(form) = &mut self.nickname else { return };
        match nickname_dialog(form) {
            DialogAction::Submit => {
                if let Some(req) = form.submit() {
                    ctx.community.submit(req);
                }
            }
            DialogAction::Cancel => {
                self.message = Some("An account is needed to transcribe".to_string());
                self.nickname = None;
                self.declined = true;
            }
            DialogAction::None => {}
        }
    }

    pub fn render(&mut self, ctx: &mut Context, click: (f32, f32, bool)) {
        let x = 80.0;
        let y = 64.0 + ui::BELOW_HEADER + 40.0;
        ui::title("Transcribe audio", x, y);
        let body_y = y + 50.0;

        if server_url().is_none() {
            ui::body(UNAVAILABLE, x, body_y, 20.0);
            return;
        }
        if self.nickname.is_some() {
            return;
        }
        if self.declined && !Self::has_account(ctx) {
            if let Some(m) = &self.message {
                ui::body(m, x, body_y, 20.0);
            }
            return;
        }
        if self.credits.as_ref().is_some_and(|c| !c.transcription_available) {
            ui::body(UNAVAILABLE, x, body_y, 20.0);
            return;
        }

        let balance = self.credits.as_ref().map(|c| c.balance_secs);
        let balance_text = match balance {
            Some(s) => format!("Balance: {} min", s.max(0) / 60),
            None => "Balance: ...".to_string(),
        };
        ply_fonts::draw_body(&balance_text, x, body_y + 4.0, 22.0, rgb(colors::PRIMARY));
        let off = (-1.0, -1.0, false);
        if ui::button("Buy minutes", x + 300.0, body_y - 24.0, 200.0, 44.0, self.packs_open, click) {
            self.packs_open = !self.packs_open;
        }
        let mut row = body_y + 50.0;
        if self.packs_open {
            let packs = self.credits.as_ref().map(|c| c.packs.clone()).unwrap_or_default();
            if packs.is_empty() {
                ui::body("No packs are for sale here", x, row + 20.0, 18.0);
            }
            let mut px = x;
            for p in &packs {
                let label = format!("{} min  {}", p.minutes, p.price_label);
                if ui::button(&label, px, row, 260.0, 48.0, false, click) {
                    ctx.community.submit(Request::Checkout(p.id.clone()));
                }
                px += 272.0;
            }
            row += 64.0;
        }

        match self.state.clone() {
            TranscribeState::Idle | TranscribeState::Failed(_) | TranscribeState::Done => {
                if let TranscribeState::Failed(reason) = &self.state {
                    ply_fonts::draw_body(reason, x, row + 24.0, 20.0, rgb(colors::ERROR));
                    row += 44.0;
                    // An upload without an answer: the saved audio goes again under the same id.
                    if self.job.as_ref().is_some_and(|j| j.id.is_empty())
                        && ui::button("Try again", x, row, 200.0, 48.0, true, click)
                    {
                        self.state = TranscribeState::Uploading;
                        self.resend_upload(ctx);
                    }
                    row += 64.0;
                }
                self.render_sources(ctx, x, row, click);
            }
            TranscribeState::Recording => {
                let secs = self.recorded.len() as f32 / self.rate.max(1) as f32;
                ply_fonts::draw_body(
                    &format!("Recording {}:{:02}", secs as u32 / 60, secs as u32 % 60),
                    x,
                    row + 30.0,
                    24.0,
                    rgb(colors::ON_SURFACE),
                );
                let level = super::record::mic_meter(ctx.midi_input.microphone_level_db());
                draw_rectangle(x, row + 50.0, 600.0, 12.0, rgb(colors::SURFACE_CONTAINER_HIGH));
                draw_rectangle(x, row + 50.0, 600.0 * level.clamp(0.0, 1.0), 12.0, rgb(colors::PRIMARY));
                if ui::button("Stop", x, row + 90.0, 200.0, 56.0, true, click) {
                    self.stop_recording();
                }
            }
            TranscribeState::Preparing => {
                ply_fonts::draw_body("Preparing audio…", x, row + 30.0, 24.0, rgb(colors::ON_SURFACE));
            }
            TranscribeState::Ready { secs, .. } => {
                let cost = cost_minutes(secs);
                ply_fonts::draw_body(
                    &format!("{}:{:02} of audio, costs {cost} min", secs as u32 / 60, secs as u32 % 60),
                    x,
                    row + 30.0,
                    22.0,
                    rgb(colors::ON_SURFACE),
                );
                let reason = disabled_reason(&self.state, balance.unwrap_or(0));
                let go = ui::button("Transcribe", x, row + 60.0, 220.0, 56.0, true, if reason.is_none() { click } else { off });
                if let Some(reason) = &reason {
                    draw_rectangle(x, row + 60.0, 220.0, 56.0, Color::new(0.0, 0.0, 0.0, 0.5));
                    ui::body(reason, x + 240.0, row + 94.0, 18.0);
                }
                if go && let Some(wav) = self.state.begin_upload() {
                    let upload_id = new_upload_id();
                    let job = JobFile { id: String::new(), upload_id: upload_id.clone(), started_at: unix_now() };
                    let keep = self.dir.as_deref().map(|d| {
                        job.save(d);
                        JobFile::audio_path(d)
                    });
                    self.job = Some(job);
                    ctx.community.submit(Request::StartTranscription { upload_id, wav, keep });
                }
                if ui::button("Choose other audio", x, row + 130.0, 260.0, 48.0, false, click) {
                    self.state.reset();
                }
            }
            TranscribeState::Uploading => {
                ply_fonts::draw_body("Uploading…", x, row + 30.0, 24.0, rgb(colors::ON_SURFACE));
            }
            TranscribeState::Queued(n) => {
                let text = if n == 0 {
                    "Checking your transcription…".to_string()
                } else {
                    format!("Waiting — {n} ahead of you")
                };
                ply_fonts::draw_body(&text, x, row + 30.0, 24.0, rgb(colors::ON_SURFACE));
                if ui::button("Cancel", x, row + 60.0, 200.0, 48.0, false, click)
                    && let Some(job) = &self.job
                {
                    ctx.community.submit(Request::CancelJob(job.id.clone()));
                }
            }
            TranscribeState::Running(p) => {
                ply_fonts::draw_body(&format!("Transcribing — {p} %"), x, row + 30.0, 24.0, rgb(colors::ON_SURFACE));
                draw_rectangle(x, row + 50.0, 600.0, 12.0, rgb(colors::SURFACE_CONTAINER_HIGH));
                draw_rectangle(x, row + 50.0, 6.0 * p as f32, 12.0, rgb(colors::PRIMARY));
            }
        }
        if let Some(m) = &self.message {
            ui::body(m, x, 1080.0 - 60.0, 18.0);
        }
    }

    fn render_sources(&mut self, ctx: &mut Context, x: f32, y: f32, click: (f32, f32, bool)) {
        let mic_ready = matches!(ctx.midi_input.microphone_status(), MicStatus::Running);
        let off = (-1.0, -1.0, false);
        if ui::button("Record", x, y, 200.0, 56.0, true, if mic_ready { click } else { off }) {
            self.start_recording();
        }
        if !mic_ready {
            draw_rectangle(x, y, 200.0, 56.0, Color::new(0.0, 0.0, 0.0, 0.5));
        }
        let loading = self.prepare.is_some();
        if ui::button("Import file", x + 220.0, y, 220.0, 56.0, false, if loading { off } else { click }) {
            self.import_file();
        }
        let hint = if loading {
            "Reading the file…"
        } else if mic_ready {
            "Record piano with the microphone, or import MP3, WAV, FLAC or OGG (up to 10 minutes)"
        } else {
            "Turn the microphone on in Settings to record, or import MP3, WAV, FLAC or OGG"
        };
        ui::body(hint, x, y + 90.0, 18.0);
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
