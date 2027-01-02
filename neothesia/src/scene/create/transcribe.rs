//! The Create page's "Transcribe audio" mode: record from the microphone or import a file, see
//! the cost and balance, buy minutes, send the audio to the community server and follow the job.
//! The state and the rules are in `create::transcribe`; this drives them, and
//! `transcribe_view` draws them.

use platform::time::{Duration, Instant};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, sync_channel};

use community_proto::credits::{Credits, JobState, Pack};
use devices::mic::{AudioTap, MicStatus};

use super::transcribe_view::TxOutcome;
use crate::community::client::ClientError;
use crate::community::server_url::server_url;
use crate::community::{Op, Request, Response};
use crate::context::Context;
use crate::create::doc::EditDoc;
use crate::create::take::Metre;
use crate::create::transcribe::{
    IMPORT_BPM, JobFile, TranscribeState, disabled_reason, new_upload_id, notes_to_take,
    prepare_audio, recording_full, start_retryable, truncate_recording,
};
use crate::scene::community::nickname_form::NicknameForm;
use crate::scene::community::user_message;
use crate::scene::community::{DialogAction, nickname_dialog};

const POLL_EVERY: Duration = Duration::from_secs(2);
const CREDITS_EVERY: Duration = Duration::from_secs(10);
pub const UNAVAILABLE: &str = "AI transcription isn't available on this server";
/// Blocks of microphone audio waiting for the page; more are dropped (and counted).
const TAP_BLOCKS: usize = 512;

/// Audio resampled and encoded on a thread: its seconds and the WAV, or why not.
type Prepared = Receiver<Result<(f32, Vec<u8>), String>>;

/// Far more than the length the server takes.
const AUDIO_LIMITS: platform::pick::Limits = &[
    ("mp3", 200 << 20),
    ("wav", 200 << 20),
    ("flac", 200 << 20),
    ("ogg", 200 << 20),
];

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
    /// The file chooser, while the player is in it.
    choosing: Option<platform::dialog::Picking>,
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
            choosing: None,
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

    pub(super) fn imported_file(&self) -> bool {
        self.file.is_some()
    }

    pub(super) fn state(&self) -> &TranscribeState {
        &self.state
    }

    pub(super) fn packs(&self) -> &[Pack] {
        self.credits.as_ref().map_or(&[], |c| &c.packs)
    }

    pub(super) fn packs_open(&self) -> bool {
        self.packs_open
    }

    /// No server in the build, or a server that cannot transcribe.
    pub(super) fn unavailable(&self) -> bool {
        server_url().is_none()
            || self
                .credits
                .as_ref()
                .is_some_and(|c| !c.transcription_available)
    }

    /// The nickname dialog is up (it takes Escape before the page does).
    pub(super) fn dialog_open(&self) -> bool {
        self.nickname.is_some()
    }

    /// Something is going on that the page must keep following after Back: audio being
    /// prepared, an upload in flight, or a job waiting or running.
    pub(super) fn keeps_running(&self) -> bool {
        matches!(
            self.state,
            TranscribeState::Preparing
                | TranscribeState::Uploading
                | TranscribeState::Queued(_)
                | TranscribeState::Running(_)
        )
    }

    /// The server knows the job, so Cancel can name it.
    pub(super) fn cancellable(&self) -> bool {
        matches!(
            self.state,
            TranscribeState::Queued(_) | TranscribeState::Running(_)
        ) && self.job.as_ref().is_some_and(|j| !j.id.is_empty())
    }

    /// The upload was never answered: the saved audio can go again under the same upload id.
    pub(super) fn can_retry(&self) -> bool {
        self.job.as_ref().is_some_and(|j| j.id.is_empty())
    }

    /// A note for the player (a checkout that opened, a recording that stopped), once.
    pub fn take_message(&mut self) -> Option<String> {
        self.message.take()
    }

    #[cfg(test)]
    pub(super) fn set_state_for_test(&mut self, state: TranscribeState, job: Option<JobFile>) {
        self.state = state;
        self.job = job;
    }

    #[cfg(test)]
    pub(super) fn open_dialog_for_test(&mut self) {
        self.nickname = Some(NicknameForm::new());
    }

    #[cfg(test)]
    pub(super) fn set_for_test(
        &mut self,
        credits: Option<Credits>,
        declined: bool,
        mic_ready: bool,
    ) {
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
        self.credits
            .as_ref()
            .map(|c| (c.balance_secs.max(0) / 60) as u32)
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
        let answers = ctx.community.poll_where(|r| {
            matches!(
                r,
                Response::Credits(_)
                    | Response::Failed {
                        op: Op::TranscribeCredits,
                        ..
                    }
            )
        });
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
        self.nickname = None;
        if matches!(self.state, TranscribeState::Recording) {
            self.state.reset();
        }
    }

    fn has_account(ctx: &Context) -> bool {
        ctx.community.account.is_some() || ctx.community.has_key
    }

    /// Per-frame work: take the worker's answers, drain the microphone, poll the job. Returns the
    /// notes to open when a job finishes. `on_page` is true on the Transcribe page itself, where
    /// a missing account asks for a nickname; on the landing a running job is only followed.
    pub fn update(&mut self, ctx: &mut Context, on_page: bool) -> Option<EditDoc> {
        server_url()?;
        self.mic_ready = matches!(ctx.midi_input.microphone_status(), MicStatus::Running);
        self.mic_level = super::record::mic_meter(ctx.midi_input.microphone_level_db());
        self.has_account = Self::has_account(ctx);
        self.drain_audio();
        self.take_chosen_file();
        self.drain_prepare();
        let now = Instant::now();
        let mut opened = None;

        let answers = ctx.community.poll_where(|r| {
            r.is_transcribe()
                || matches!(
                    r,
                    Response::Failed {
                        op: Op::Account,
                        ..
                    }
                )
        });
        for r in answers {
            if let Some(doc) = self.apply(r) {
                opened = Some(doc);
            }
        }

        if !Self::has_account(ctx) {
            if on_page && !self.declined {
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
                    if let Some(request) = self.resend_request() {
                        ctx.community.submit(request);
                    }
                } else {
                    self.state = TranscribeState::Queued(0);
                    self.job = Some(job);
                }
            }
        }
        if !self.credits_in_flight
            && self
                .last_credits
                .is_none_or(|t| now.duration_since(t) >= CREDITS_EVERY)
        {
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

    fn resend_request(&self) -> Option<Request> {
        let (Some(job), Some(dir)) = (&self.job, &self.dir) else {
            return None;
        };
        Some(Request::ResumeTranscription {
            upload_id: job.upload_id.clone(),
            path: JobFile::audio_path(dir),
        })
    }

    fn apply(&mut self, response: Response) -> Option<EditDoc> {
        match response {
            Response::Credits(c) => {
                self.credits_in_flight = false;
                self.credits = Some(c);
            }
            Response::CheckoutUrl(url) if !url.starts_with("https://") => {
                self.message =
                    Some("The server sent a checkout address that is not safe to open".to_string());
            }
            Response::CheckoutUrl(url) => match platform::open_url(&url) {
                Ok(()) => {
                    self.message = Some("The checkout opened in your browser".to_string());
                    // Look for the new balance soon.
                    self.last_credits = None;
                }
                Err(_) => self.message = Some("Could not open your browser".to_string()),
            },
            Response::JobStarted(created) => {
                let upload_id = self
                    .job
                    .as_ref()
                    .map(|j| j.upload_id.clone())
                    .unwrap_or_default();
                let job = JobFile {
                    id: created.id,
                    upload_id,
                    started_at: unix_now(),
                };
                if let Some(dir) = &self.dir {
                    job.save(dir);
                    let _ = platform::fs::remove_file(JobFile::audio_path(dir));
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
                            self.state
                                .failed("No notes were found in the audio".to_string());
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
            Response::Failed {
                op: Op::Account,
                error,
            } => {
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
                if matches!(error, ClientError::Api(e) if e.code == community_proto::api::ApiErrorCode::NotFound)
                {
                    self.forget_job();
                    self.state
                        .failed("The server no longer has this transcription".to_string());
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
                self.state
                    .prepared(Err("Could not read that file".to_string()));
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
        let spawned = platform::task::spawn("audio-prepare", move || {
            let _ = tx.send(prepare_audio(&samples, rate));
        });
        if spawned.is_err() {
            self.prepare = None;
            self.state
                .prepared(Err("Could not prepare the audio".to_string()));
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
        let dialog =
            platform::dialog::FileDialog::new().add_filter("Audio", &["mp3", "wav", "flac", "ogg"]);
        self.choosing = Some(platform::dialog::ask_for_file(dialog, AUDIO_LIMITS));
        self.take_chosen_file();
    }

    /// Decodes the chosen file, once there is one.
    fn take_chosen_file(&mut self) {
        let Some(picked) = self.choosing.as_ref().and_then(|p| p.poll()) else {
            return;
        };
        self.choosing = None;
        if !picked.refused.is_empty() {
            self.state.start_preparing();
            self.state
                .prepared(Err("Could not read that file".to_string()));
        }
        let Some(path) = picked.files.into_iter().next() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.prepare = Some(rx);
        self.importing = true;
        self.file = path.file_name().map(|n| n.to_string_lossy().into_owned());
        self.state.start_preparing();
        self.message = None;
        let spawned = platform::task::spawn("audio-import", move || {
            let result = (|| {
                let bytes = platform::fs::read(&path)
                    .map_err(|_| "Could not read that file".to_string())?;
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(str::to_lowercase);
                platform::dialog::discard(&path);
                let samples = neothesia_ai::audio::decode_to_16k_mono(&bytes, ext.as_deref())
                    .map_err(|_| "That audio file could not be decoded".to_string())?;
                prepare_audio(&samples, community_proto::wav::SAMPLE_RATE)
            })();
            let _ = tx.send(result);
        });
        if spawned.is_err() {
            self.prepare = None;
            self.importing = false;
            self.state
                .prepared(Err("Could not read that file".to_string()));
        }
    }

    /// The nickname dialog, when an account is needed. Drawn last so it sits over the page.
    pub fn render_dialogs(&mut self, ctx: &mut Context) {
        let Some(form) = &mut self.nickname else {
            return;
        };
        match nickname_dialog(form) {
            DialogAction::Submit => {
                if let Some(req) = form.submit() {
                    ctx.community.submit(req);
                }
            }
            DialogAction::Cancel => self.nickname_cancelled(),
            DialogAction::None => {}
        }
    }

    /// The nickname dialog was cancelled: it stays closed and the page says "An account is
    /// needed to transcribe" until the player asks again or leaves and returns.
    pub(super) fn nickname_cancelled(&mut self) {
        self.nickname = None;
        self.declined = true;
    }

    /// What the page chose, carried out. Returns what to send to the community worker; leaving
    /// the page (`back`) is the scene's.
    pub fn act(&mut self, out: &TxOutcome) -> Vec<Request> {
        let mut requests = Vec::new();
        if out.toggle_packs {
            self.packs_open = !self.packs_open;
        }
        if out.open_packs {
            self.packs_open = true;
        }
        if let Some(id) = &out.pack {
            requests.push(Request::Checkout(id.clone()));
        }
        if out.choose_nickname {
            self.declined = false;
        }
        if out.record && self.mic_ready {
            self.start_recording();
        }
        if out.stop && matches!(self.state, TranscribeState::Recording) {
            self.stop_recording();
        }
        if out.import && self.prepare.is_none() {
            self.import_file();
        }
        if out.choose_other {
            self.state.reset();
        }
        if out.try_again {
            if self.can_retry() {
                self.state = TranscribeState::Uploading;
                requests.extend(self.resend_request());
            } else {
                self.state.reset();
            }
        }
        if out.transcribe
            && disabled_reason(
                &self.state,
                self.credits.as_ref().map_or(0, |c| c.balance_secs),
            )
            .is_none()
        {
            requests.extend(self.begin_upload());
        }
        if out.cancel && self.cancellable() {
            requests.extend(self.job.as_ref().map(|j| Request::CancelJob(j.id.clone())));
        }
        requests
    }

    /// Transcribe pressed: the audio is saved with its upload id (so a lost answer can be
    /// retried without charging twice) and sent.
    fn begin_upload(&mut self) -> Option<Request> {
        let wav = self.state.begin_upload()?;
        let upload_id = new_upload_id();
        let job = JobFile {
            id: String::new(),
            upload_id: upload_id.clone(),
            started_at: unix_now(),
        };
        let keep = self.dir.as_deref().map(|d| {
            job.save(d);
            JobFile::audio_path(d)
        });
        self.job = Some(job);
        Some(Request::StartTranscription {
            upload_id,
            wav,
            keep,
        })
    }
}

fn unix_now() -> i64 {
    platform::time::SystemTime::now()
        .duration_since(platform::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::create::data::{TxCard, tx_card};

    fn panel() -> TranscribePanel {
        TranscribePanel::with_tap(AudioTap::new(), None)
    }

    fn job(id: &str) -> JobFile {
        JobFile {
            id: id.to_string(),
            upload_id: "up-1".to_string(),
            started_at: 0,
        }
    }

    fn credits(minutes: i64) -> Credits {
        let packs = vec![Pack {
            id: "pack-30".to_string(),
            minutes: 30,
            price_label: "\u{20ac}3.00".to_string(),
        }];
        Credits {
            balance_secs: minutes * 60,
            packs,
            transcription_available: true,
        }
    }

    fn ready() -> TranscribeState {
        TranscribeState::Ready {
            secs: 192.0,
            wav: vec![1, 2, 3],
        }
    }

    #[test]
    fn cancel_sends_cancel_job_for_a_job_the_server_knows() {
        let mut p = panel();
        p.set_state_for_test(TranscribeState::Running(30), Some(job("job-1")));
        let sent = p.act(&TxOutcome {
            cancel: true,
            ..Default::default()
        });
        assert!(matches!(sent.as_slice(), [Request::CancelJob(id)] if id == "job-1"));
        // Queued too; an upload without an answer has no job to cancel yet.
        p.set_state_for_test(TranscribeState::Queued(2), Some(job("job-2")));
        assert!(
            matches!(p.act(&TxOutcome { cancel: true, ..Default::default() }).as_slice(), [Request::CancelJob(id)] if id == "job-2")
        );
        p.set_state_for_test(TranscribeState::Uploading, Some(job("")));
        assert!(
            p.act(&TxOutcome {
                cancel: true,
                ..Default::default()
            })
            .is_empty()
        );
    }

    #[test]
    fn buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout() {
        let mut p = panel();
        p.set_for_test(Some(credits(42)), false, true);
        assert!(!p.packs_open());
        p.act(&TxOutcome {
            toggle_packs: true,
            ..Default::default()
        });
        assert!(p.packs_open());
        assert_eq!(p.packs().len(), 1);
        let sent = p.act(&TxOutcome {
            pack: Some("pack-30".to_string()),
            ..Default::default()
        });
        assert!(matches!(sent.as_slice(), [Request::Checkout(id)] if id == "pack-30"));
        p.act(&TxOutcome {
            toggle_packs: true,
            ..Default::default()
        });
        assert!(!p.packs_open());
        // "Buy minutes" on the not-enough card opens them and never closes them.
        p.act(&TxOutcome {
            open_packs: true,
            ..Default::default()
        });
        p.act(&TxOutcome {
            open_packs: true,
            ..Default::default()
        });
        assert!(p.packs_open());
    }

    #[test]
    fn cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe() {
        let mut p = panel();
        p.open_dialog_for_test();
        assert!(p.dialog_open());
        assert_eq!(tx_card(p.state(), &p), TxCard::Idle { mic: false });
        p.nickname_cancelled();
        assert!(!p.dialog_open(), "nothing is left open");
        assert_eq!(tx_card(p.state(), &p), TxCard::NeedAccount);
        assert_eq!(
            crate::scene::create::transcribe_view::NEED_ACCOUNT,
            "An account is needed to transcribe"
        );
        // "Choose a nickname" asks again; leaving the page forgets the refusal.
        p.act(&TxOutcome {
            choose_nickname: true,
            ..Default::default()
        });
        assert_eq!(tx_card(p.state(), &p), TxCard::Idle { mic: false });
        p.nickname_cancelled();
        p.leave();
        assert_eq!(tx_card(p.state(), &p), TxCard::Idle { mic: false });
    }

    #[test]
    fn transcribe_sends_the_audio_only_when_the_balance_covers_it() {
        let mut p = panel();
        p.set_state_for_test(ready(), None);
        let go = TxOutcome {
            transcribe: true,
            ..Default::default()
        };
        assert!(p.act(&go).is_empty(), "the balance is unknown");
        p.set_for_test(Some(credits(2)), false, true);
        assert!(p.act(&go).is_empty(), "4 minutes are needed, 2 are left");
        assert!(matches!(p.state(), TranscribeState::Ready { .. }));
        p.set_for_test(Some(credits(42)), false, true);
        let sent = p.act(&go);
        assert!(
            matches!(sent.as_slice(), [Request::StartTranscription { wav, .. }] if wav == &[1, 2, 3])
        );
        assert_eq!(p.state(), &TranscribeState::Uploading);
        assert!(p.can_retry(), "the upload has no answer yet");
    }

    #[test]
    fn try_again_resends_a_lost_upload_or_starts_over() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = TranscribePanel::with_tap(AudioTap::new(), Some(dir.path().to_path_buf()));
        p.set_state_for_test(
            TranscribeState::Failed("Could not reach the server".to_string()),
            Some(job("")),
        );
        let again = TxOutcome {
            try_again: true,
            ..Default::default()
        };
        let sent = p.act(&again);
        assert!(
            matches!(sent.as_slice(), [Request::ResumeTranscription { upload_id, .. }] if upload_id == "up-1")
        );
        assert_eq!(p.state(), &TranscribeState::Uploading);
        p.set_state_for_test(
            TranscribeState::Failed("The server no longer has this transcription".to_string()),
            None,
        );
        assert!(p.act(&again).is_empty());
        assert_eq!(p.state(), &TranscribeState::Idle);
    }

    #[test]
    fn choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = TranscribePanel::with_tap(AudioTap::new(), Some(dir.path().to_path_buf()));
        p.set_state_for_test(
            TranscribeState::Failed("Could not reach the server".to_string()),
            Some(job("")),
        );
        assert!(p.can_retry());
        assert!(
            p.act(&TxOutcome {
                choose_other: true,
                ..Default::default()
            })
            .is_empty()
        );
        assert_eq!(
            p.state(),
            &TranscribeState::Idle,
            "back to Record and Import"
        );
        // Without a lost upload "Try again" itself returns to the audio choice.
        p.set_state_for_test(
            TranscribeState::Failed("No notes were found".to_string()),
            None,
        );
        assert!(!p.can_retry());
        p.act(&TxOutcome {
            try_again: true,
            ..Default::default()
        });
        assert_eq!(p.state(), &TranscribeState::Idle);
    }

    #[test]
    fn record_needs_a_microphone_and_choose_other_audio_starts_over() {
        let mut p = panel();
        p.act(&TxOutcome {
            record: true,
            ..Default::default()
        });
        assert_eq!(
            p.state(),
            &TranscribeState::Idle,
            "no microphone, no recording"
        );
        p.set_for_test(None, false, true);
        p.act(&TxOutcome {
            record: true,
            ..Default::default()
        });
        assert_eq!(p.state(), &TranscribeState::Recording);
        p.leave();
        assert_eq!(
            p.state(),
            &TranscribeState::Idle,
            "Back drops an unfinished recording"
        );
        p.set_state_for_test(ready(), None);
        p.act(&TxOutcome {
            choose_other: true,
            ..Default::default()
        });
        assert_eq!(p.state(), &TranscribeState::Idle);
    }
}
