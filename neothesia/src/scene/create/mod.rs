//! The Create page: record a take, fix it in a piano roll, save it as a MIDI file in
//! "My recordings".

mod data;
mod piano_roll;
mod record;
mod save_form;
mod transcribe;
mod view;

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use midi_file::midly::MidiMessage;
use neothesia_core::design::colors;

use crate::NeothesiaEvent;
use crate::community::server_url::server_url;
use crate::community::share::ShareTarget;
use crate::context::Context;
use crate::create::doc::{Command, EditDoc, Editor, Grid, MAX_BPM, MIN_BPM};
use crate::create::store::{self, SaveError, SaveTarget};
use crate::create::take::Metre;
use crate::gfx::prelude::*;
use crate::output_manager::OutputConnection;
use crate::scene::courses::ui::{self, rgb};
use crate::scene::library::query::Source;
use crate::scene::ply_fonts;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::layout::Rect;
use crate::ui::shell::{SidebarItem, content_rect, set_nav_locked};
use crate::virtual_resolution::vmouse;

use self::data::{RecordingRowView, TakeView};
use self::piano_roll::{PianoRoll, Playback, RollInput, channel_of};
use self::record::{Inputs, RecordSettings, Take};
use self::save_form::{FormAction, SaveForm};

const DRAFT_EVERY: Duration = Duration::from_secs(10);

/// Metronome notes as `(channel, note, velocity, on)`.
type Clicks = Vec<(u8, u8, u8, bool)>;

/// What a confirmed discard goes on to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    New,
}

/// The question the page is asking about an unsaved recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftPrompt {
    None,
    /// "Discard unsaved recording?"
    ConfirmDiscard(After),
}

/// A draft found on disk when the page was entered. While it is neither resumed nor discarded
/// nothing may record, edit or write a draft over it. `open` is the recording the player came
/// to edit, opened only after the draft is discarded.
pub struct DraftGuard {
    draft: Option<EditDoc>,
    open: Option<PathBuf>,
}

impl DraftGuard {
    pub fn new(draft: Option<EditDoc>, open: Option<PathBuf>) -> Self {
        Self { draft, open }
    }

    /// True while the player still has to choose Resume or Discard.
    pub fn blocked(&self) -> bool {
        self.draft.is_some()
    }

    /// Resume: hands over the draft; the recording that was asked for is dropped.
    pub fn resume(&mut self) -> Option<EditDoc> {
        self.open = None;
        self.draft.take()
    }

    /// Discard: the guard opens; returns the recording to open, if one was asked for.
    pub fn discard(&mut self) -> Option<PathBuf> {
        self.draft = None;
        self.open.take()
    }

    /// The recording to open right away, when there is no draft in the way.
    pub fn open_now(&mut self) -> Option<PathBuf> {
        if self.blocked() { None } else { self.open.take() }
    }
}

/// Whether saving writes over the file being edited: only when the title is unchanged (it is
/// the same recording). A new title goes through the name rules and keeps the old file.
pub fn save_target(current: Option<&std::path::Path>, loaded_title: &str, new_title: &str) -> SaveTarget {
    match current {
        Some(path) if loaded_title.trim() == new_title.trim() => SaveTarget::Replace(path.to_path_buf()),
        _ => SaveTarget::New,
    }
}

/// Send a message to the game output, registered with the microphone feedback guard so the
/// microphone never records what the page itself sounds (the metronome, playback).
fn send_tracked(conn: &OutputConnection, channel: u8, message: MidiMessage) {
    conn.midi_event(channel.into(), message);
}

fn note_message(pitch: u8, vel: u8, on: bool) -> MidiMessage {
    let key = pitch.into();
    if on {
        MidiMessage::NoteOn { key, vel: vel.into() }
    } else {
        MidiMessage::NoteOff { key, vel: 0.into() }
    }
}

/// The event a landing link asks for. A running take never leaves the page: the sidebar is
/// locked, and so are these.
fn leave_event(
    take_running: bool,
    open_settings: bool,
    share: Option<PathBuf>,
    library: bool,
    pending: &mut Option<Source>,
) -> Option<NeothesiaEvent> {
    if take_running {
        return None;
    }
    if open_settings {
        return Some(NeothesiaEvent::ShowSettings);
    }
    if let Some(path) = share {
        return Some(NeothesiaEvent::ShareToCommunity(ShareTarget::Song(path)));
    }
    library.then(|| library_event(pending))
}

/// "Open in Library": the Library opens on Recordings (it reads the pending source once).
fn library_event(pending: &mut Option<Source>) -> NeothesiaEvent {
    *pending = Some(Source::Recordings);
    NeothesiaEvent::ShowSongLibrary(None)
}

/// What to ask before New or opening another recording, when `unsaved` work would be lost.
pub fn leave_prompt(unsaved: bool, after: After) -> DraftPrompt {
    if unsaved { DraftPrompt::ConfirmDiscard(after) } else { DraftPrompt::None }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Record,
    Edit,
    Transcribe,
}

pub struct CreateScene {
    mode: Mode,
    settings: RecordSettings,
    take: Option<Take>,
    editor: Editor,
    roll: PianoRoll,
    playback: Option<Playback>,
    form: Option<SaveForm>,
    prompt: DraftPrompt,
    /// The draft found on entering; blocks recording and editing until resumed or discarded.
    guard: DraftGuard,
    transcribe: transcribe::TranscribePanel,
    quantize_menu: bool,
    /// Edits since the last save or open.
    dirty: bool,
    /// The file being edited, when the recording came from one.
    current: Option<PathBuf>,
    title: String,
    artist: String,
    dir: Option<PathBuf>,
    last_draft: Instant,
    ui: view::CreateUi,
    /// The files in My recordings, newest first; read when the page is built and after a save.
    recordings: Vec<RecordingRowView>,
    /// What `render` saw the player choose; `update` acts on it (nothing touches the disk in
    /// `render`).
    outcome: view::Outcome,
    form_action: FormAction,
    discard: Option<view::Discard>,
    /// A New with nothing unsaved: runs at the next update.
    after_now: Option<After>,
    /// The output, kept so the page can silence what it sounds when it is dropped.
    conn: Option<OutputConnection>,
}

impl CreateScene {
    pub fn new(ctx: &mut Context, open: Option<PathBuf>) -> Self {
        let dir = store::recordings_dir();
        let found_draft = dir.as_deref().and_then(store::read_draft);
        let transcribe = transcribe::TranscribePanel::new(ctx, dir.clone());
        let mut scene = Self::build(dir, found_draft, open, transcribe);
        if let Some(path) = scene.guard.open_now() {
            scene.open_file(ctx, path);
        } else if !scene.guard.blocked() && transcribe::has_saved_job(scene.dir.as_deref()) {
            // A transcription was running when the game closed: go back to it.
            scene.mode = Mode::Transcribe;
        }
        // The landing shows the balance once the server has answered.
        scene.transcribe.update_balance(ctx);
        scene
    }

    /// The page without a `Context`: what `new` builds, and what the tests build.
    fn build(dir: Option<PathBuf>, found_draft: Option<EditDoc>, open: Option<PathBuf>, transcribe: transcribe::TranscribePanel) -> Self {
        let mut scene = Self {
            mode: Mode::Record,
            settings: RecordSettings::default(),
            take: None,
            editor: Editor::default(),
            roll: PianoRoll::new(Metre::FourFour.default_grid()),
            playback: None,
            form: None,
            prompt: DraftPrompt::None,
            guard: DraftGuard::new(found_draft, open),
            transcribe,
            quantize_menu: false,
            dirty: false,
            current: None,
            title: String::new(),
            artist: String::new(),
            dir,
            last_draft: Instant::now(),
            ui: view::CreateUi::default(),
            recordings: Vec::new(),
            outcome: view::Outcome::default(),
            form_action: FormAction::None,
            discard: None,
            after_now: None,
            conn: None,
        };
        scene.refresh_recordings();
        scene
    }

    fn refresh_recordings(&mut self) {
        let entries = self.dir.as_deref().map(store::list_recordings).unwrap_or_default();
        self.recordings = data::recording_rows(&entries, data::local_date(SystemTime::now()));
    }

    fn open_file(&mut self, ctx: &mut Context, path: PathBuf) {
        match store::open(&path) {
            Ok(doc) => {
                let meta = store::read_meta(&path);
                self.title = meta.as_ref().and_then(|m| m.title.clone()).unwrap_or_default();
                self.artist = meta.and_then(|m| m.artist).unwrap_or_default();
                self.load_doc(doc);
                self.current = Some(path);
                self.dirty = false;
            }
            Err(e) => ctx.toast.show(format!("Could not open the recording: {e}")),
        }
    }

    fn load_doc(&mut self, doc: EditDoc) {
        self.roll = PianoRoll::new(doc.metre.default_grid());
        self.roll.frame_notes(&doc);
        self.editor = Editor::new(doc);
        self.mode = Mode::Edit;
        self.current = None;
        self.form = None;
        self.playback = None;
    }

    fn new_recording(&mut self) {
        self.editor = Editor::default();
        self.mode = Mode::Record;
        self.current = None;
        self.title.clear();
        self.artist.clear();
        self.dirty = false;
        self.form = None;
        self.playback = None;
        self.refresh_recordings();
    }

    fn discard_draft(&mut self) {
        self.guard.discard();
        if let Some(dir) = &self.dir {
            store::clear_draft(dir);
        }
    }

    fn send(ctx: &Context, channel: u8, message: MidiMessage) {
        send_tracked(ctx.output_manager.connection(), channel, message);
    }

    fn send_note(ctx: &Context, channel: u8, pitch: u8, vel: u8, on: bool) {
        Self::send(ctx, channel, note_message(pitch, vel, on));
    }

    fn inputs(ctx: &Context) -> Inputs {
        Inputs::from_devices(&ctx.midi_input.devices(), &ctx.midi_input.microphone_status())
    }

    fn start_take(&mut self, ctx: &mut Context) {
        if self.guard.blocked() {
            return;
        }
        self.stop_playback(ctx);
        self.conn = Some(ctx.output_manager.connection().clone());
        self.begin_take(Instant::now());
    }

    /// The take starts with the settings on the page, unless a draft still waits.
    fn begin_take(&mut self, now: Instant) -> bool {
        if self.guard.blocked() {
            return false;
        }
        self.take = Some(Take::begin(&self.settings, now));
        true
    }

    /// Stop the running take and open what it recorded.
    fn stop_take(&mut self, ctx: &mut Context) {
        let Some((clicks, recorded)) = self.end_take(Instant::now()) else { return };
        for (ch, note, vel, on) in clicks {
            Self::send_note(ctx, ch, note, vel, on);
        }
        if !recorded {
            ctx.toast.show("Nothing was recorded");
        }
    }

    /// The take's end without the sound and the toast: the clicks still sounding, and whether
    /// notes were recorded (they open in the editor).
    fn end_take(&mut self, now: Instant) -> Option<(Clicks, bool)> {
        let mut take = self.take.take()?;
        let clicks = take.release_clicks();
        let fin = take.finish(now);
        let recorded = match fin.notes {
            Ok(notes) => {
                let doc = EditDoc { notes, bpm: fin.bpm, metre: fin.metre, ..EditDoc::default() };
                self.load_doc(doc);
                self.dirty = true;
                self.title.clear();
                self.artist.clear();
                // Never lose a take: write it now, not at the next timer tick.
                self.write_draft_if_dirty();
                true
            }
            Err(_) => false,
        };
        Some((clicks, recorded))
    }

    fn stop_playback(&mut self, ctx: &Context) {
        if let Some(mut p) = self.playback.take() {
            for (hand, pitch) in p.release_all() {
                Self::send_note(ctx, channel_of(hand), pitch, 0, false);
            }
        }
    }

    fn toggle_playback(&mut self, ctx: &Context) {
        if let Some(p) = &self.playback {
            self.roll.cursor = p.beat_at(Instant::now());
            self.stop_playback(ctx);
        } else if !self.editor.doc.notes.is_empty() {
            self.conn = Some(ctx.output_manager.connection().clone());
            self.playback = Some(Playback::new(&self.editor.doc, self.roll.cursor, Instant::now()));
        }
    }

    /// Everything that must stop before the page is left.
    fn before_leave(&mut self, ctx: &mut Context) {
        self.transcribe.stop_listening();
        self.stop_playback(ctx);
        if self.take.is_some() {
            self.stop_take(ctx);
        }
        self.write_draft_if_dirty();
    }

    fn write_draft_if_dirty(&mut self) {
        if self.dirty
            && !self.guard.blocked()
            && self.mode == Mode::Edit
            && let Some(dir) = &self.dir
        {
            store::write_draft(dir, &self.editor.doc);
        }
        self.last_draft = Instant::now();
    }

    /// Every `DRAFT_EVERY`: the take so far while recording, else the edits.
    fn write_draft_if_due(&mut self, now: Instant) {
        if now.duration_since(self.last_draft) < DRAFT_EVERY {
            return;
        }
        if let (Some(take), Some(dir)) = (&self.take, &self.dir)
            && !self.guard.blocked()
        {
            if let Some(doc) = take.snapshot_doc(now) {
                store::write_draft(dir, &doc);
            }
            self.last_draft = now;
        } else {
            self.write_draft_if_dirty();
        }
    }

    fn save(&mut self, ctx: &mut Context, target: Option<SaveTarget>) {
        let (Some(dir), Some(form)) = (self.dir.clone(), self.form.as_mut()) else { return };
        let title = form.title.text.trim().to_string();
        let artist = form.artist_text();
        let target = target.unwrap_or_else(|| save_target(self.current.as_deref(), &self.title, &title));
        match store::save(&dir, &self.editor.doc, &title, artist.as_deref(), target) {
            Ok(path) => {
                self.current = Some(path);
                self.title = title;
                self.artist = artist.unwrap_or_default();
                self.dirty = false;
                self.form = None;
                self.refresh_recordings();
                ctx.toast.show("Saved to My recordings");
                ctx.rescan_library();
            }
            Err(SaveError::NameTaken(path)) => form.set_name_taken(path),
            Err(e) => form.error = Some(e.to_string()),
        }
    }

    fn apply(&mut self, command: Command) {
        self.editor.apply(command);
        self.dirty = true;
    }

    /// Ask before leaving unsaved work; with none, `update` carries on right away.
    fn ask(&mut self, after: After) {
        match leave_prompt(self.dirty, after.clone()) {
            DraftPrompt::None => self.after_now = Some(after),
            prompt => {
                self.prompt = prompt;
                self.ui.ask_discard();
            }
        }
    }

    fn run_after(&mut self, ctx: &mut Context, after: After) {
        self.stop_playback(ctx);
        self.discard_draft();
        match after {
            After::New => self.new_recording(),
        }
    }
}

impl Drop for CreateScene {
    fn drop(&mut self) {
        set_nav_locked(false);
        // The sidebar and Back leave without `before_leave`: silence what the page sounds.
        self.transcribe.stop_listening();
        if let Some(conn) = &self.conn {
            if let Some(p) = &mut self.playback {
                for (hand, pitch) in p.release_all() {
                    send_tracked(conn, channel_of(hand), note_message(pitch, 0, false));
                }
            }
            if let Some(take) = &mut self.take {
                for (ch, note, vel, on) in take.release_clicks() {
                    send_tracked(conn, ch, note_message(note, vel, on));
                }
            }
        }
        // Closing the app mid-take: stop it and keep what was played.
        if let Some(take) = self.take.take() {
            let fin = take.finish(Instant::now());
            if let Ok(notes) = fin.notes {
                self.editor = Editor::new(EditDoc { notes, bpm: fin.bpm, metre: fin.metre, ..EditDoc::default() });
                self.mode = Mode::Edit;
                self.dirty = true;
            }
        }
        self.write_draft_if_dirty();
    }
}

impl PlyScene for CreateScene {
    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Create)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Create)
    }

    fn handle_midi_event_stamped(
        &mut self,
        _channel: u8,
        message: &MidiMessage,
        at: Instant,
        offset_secs: f64,
        from_mic: bool,
    ) {
        if let Some(take) = &mut self.take {
            take.on_event(message, at, offset_secs, from_mic);
        }
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let now = Instant::now();
        self.sync_nav_lock();

        if let Some(take) = &mut self.take {
            for (ch, note, vel, on) in take.due_clicks(now) {
                Self::send_note(ctx, ch, note, vel, on);
            }
        }
        if let Some(take) = &self.take {
            let inputs = Self::inputs(ctx);
            if take.limit_reached(now) {
                ctx.toast.show("Recordings stop after 20 minutes");
                self.stop_take(ctx);
            } else if inputs.lost(take.input()) {
                // The device went away mid-take: keep what was played.
                ctx.toast.show("Input disconnected, the take was kept");
                self.stop_take(ctx);
            }
        }
        if self.take.is_none() && self.mode == Mode::Record {
            self.settings.input = Self::inputs(ctx).pick(self.settings.input);
        }

        if let Some(p) = &mut self.playback {
            for (on, hand, pitch, vel) in p.due(now) {
                Self::send_note(ctx, channel_of(hand), pitch, vel, on);
            }
            self.roll.cursor = p.beat_at(now);
            if p.finished(now) {
                self.stop_playback(ctx);
                self.roll.cursor = self.editor.doc.start_marker;
            }
        }

        if self.roll_shortcuts_on() {
            let command = crate::gfx::command_down();
            if is_key_pressed(KeyCode::Space) {
                self.toggle_playback(ctx);
            }
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace)) && !self.editor.doc.selection.is_empty() {
                let ids = self.editor.doc.selection.iter().copied().collect();
                self.apply(Command::Delete(ids));
            }
            if command && is_key_pressed(KeyCode::Z) {
                let moved = if crate::gfx::shift_down() { self.editor.redo() } else { self.editor.undo() };
                self.dirty |= moved;
                self.roll.cancel_drag();
            }
        }

        // Escape: the dialogs close on it in `render`, a running take ignores it, and the
        // landing goes Back through the shell. The editor and Transcribe still leave the page
        // themselves until they move onto the shell.
        if is_key_pressed(KeyCode::Escape)
            && self.take.is_none()
            && self.form.is_none()
            && self.prompt == DraftPrompt::None
            && self.mode != Mode::Record
        {
            self.before_leave(ctx);
            return Some(NeothesiaEvent::Back);
        }

        self.apply_answers(ctx);
        let out = std::mem::take(&mut self.outcome);
        let event = self.act(ctx, out);

        if self.mode == Mode::Transcribe
            && self.take.is_none()
            && let Some(doc) = self.transcribe.update(ctx)
        {
            self.load_doc(doc);
            self.dirty = true;
            self.title.clear();
            self.artist.clear();
            self.write_draft_if_dirty();
        } else if self.mode == Mode::Record {
            self.transcribe.update_balance(ctx);
        }

        self.write_draft_if_due(now);

        if event.is_some() {
            self.before_leave(ctx);
        }
        event
    }

    fn render(&mut self, ctx: &mut Context) {
        self.swallow_escape();
        // An open menu or dialog takes Escape before the page does.
        self.ui.overlays.handle_escape();
        let content = content_rect();
        let mut out = view::Outcome::default();
        match self.mode {
            Mode::Record => out = self.render_record(ctx, content),
            Mode::Edit | Mode::Transcribe => self.render_legacy(ctx, content),
        }
        if let Some(form) = &mut self.form {
            let action = view::save_dialog(form);
            if action != FormAction::None {
                self.form_action = action;
            }
        }
        if self.mode == Mode::Transcribe {
            self.transcribe.render_dialogs(ctx);
        }
        if let Some(answer) = view::overlays(&mut self.ui, &mut out) {
            self.discard = Some(answer);
        }
        self.outcome.absorb(out);
    }
}

impl CreateScene {
    /// The sidebar stays shut from the count-in until Stop.
    fn sync_nav_lock(&self) {
        set_nav_locked(self.take.is_some());
    }

    /// A running take ignores Escape: nothing may turn it into Back.
    fn swallow_escape(&self) {
        if self.take.is_some() {
            crate::ui::kit::focus::consume(KeyCode::Escape);
        }
    }

    /// The roll's Space, Delete and undo keys. With a dialog open they are not read: Space and
    /// Delete belong to the dialog's text.
    fn roll_shortcuts_on(&self) -> bool {
        self.mode == Mode::Edit && self.prompt == DraftPrompt::None && self.form.is_none()
    }

    /// What the dialogs answered in `render`, now that the disk may be touched.
    fn apply_answers(&mut self, ctx: &mut Context) {
        match self.discard.take() {
            Some(view::Discard::Confirmed) => {
                if let DraftPrompt::ConfirmDiscard(after) = std::mem::replace(&mut self.prompt, DraftPrompt::None) {
                    self.run_after(ctx, after);
                }
            }
            Some(view::Discard::Kept) => self.prompt = DraftPrompt::None,
            None => {}
        }
        if let Some(after) = self.after_now.take() {
            self.run_after(ctx, after);
        }
        match std::mem::replace(&mut self.form_action, FormAction::None) {
            FormAction::None => {}
            FormAction::Cancel => self.form = None,
            FormAction::Save => self.save(ctx, None),
            FormAction::Replace(path) => self.save(ctx, Some(SaveTarget::Replace(path))),
            FormAction::SaveAsNew => {
                if let (Some(dir), Some(form)) = (self.dir.clone(), &self.form) {
                    let path = store::next_free_name(&dir, &store::slug(form.title.text.trim()));
                    self.save(ctx, Some(SaveTarget::Replace(path)));
                }
            }
        }
    }

    /// What the landing asked for. A waiting draft keeps Record, Empty roll, Edit and
    /// Transcribe off until it is resumed or discarded.
    fn act(&mut self, ctx: &mut Context, out: view::Outcome) -> Option<NeothesiaEvent> {
        if out.stop {
            self.stop_take(ctx);
        }
        if out.resume
            && let Some(doc) = self.guard.resume()
        {
            self.load_doc(doc);
            self.dirty = true;
        }
        if out.discard_draft {
            let open = self.guard.discard();
            if let Some(dir) = &self.dir {
                store::clear_draft(dir);
            }
            if let Some(path) = open {
                self.open_file(ctx, path);
            }
        }
        if !self.guard.blocked() && self.take.is_none() {
            if out.record {
                self.start_take(ctx);
            } else if out.empty_roll {
                let doc = EditDoc { bpm: self.settings.bpm, metre: self.settings.metre, ..EditDoc::default() };
                self.load_doc(doc);
            } else if out.transcribe || out.buy_minutes {
                if out.buy_minutes {
                    self.transcribe.open_packs();
                }
                self.mode = Mode::Transcribe;
            } else if let Some(path) = out.edit {
                self.open_file(ctx, path);
            }
        }
        leave_event(self.take.is_some(), out.open_settings, out.share, out.library, &mut ctx.pending_library_source)
    }

    fn render_record(&mut self, ctx: &mut Context, content: Rect) -> view::Outcome {
        let mic = record::mic_meter(ctx.midi_input.microphone_level_db());
        self.draw_record(Self::inputs(ctx), mic, server_url().is_some(), Instant::now(), content)
    }

    /// The landing, from what `render_record` read of the app.
    fn draw_record(&mut self, inputs: Inputs, mic: f32, server: bool, now: Instant, content: Rect) -> view::Outcome {
        let take = self.take.as_ref().map(|t| TakeView::of(t, now, Some(mic)));
        let props = view::Props {
            inputs,
            server,
            balance: self.transcribe.balance_minutes(),
            draft_waiting: self.guard.blocked(),
            recordings: &self.recordings,
            take: take.as_ref(),
        };
        view::draw(&mut self.ui, &mut self.settings, &props, content)
    }

    /// The editor and Transcribe: their old drawing, moved into the content area until their
    /// own tasks put them on the kit.
    fn render_legacy(&mut self, ctx: &mut Context, content: Rect) {
        let (mx, my) = vmouse();
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        let modal = self.prompt != DraftPrompt::None || self.form.is_some();
        crate::gfx::set_paint_offset(content.x);
        let click = (mx - content.x, my, pressed && !modal);
        ui::title("Create", 80.0, 64.0 + ui::BELOW_HEADER - 12.0);
        match self.mode {
            Mode::Edit => self.render_edit(ctx, click, modal),
            _ => self.render_transcribe(ctx, click),
        }
        crate::gfx::clear_paint_offset();
    }

    fn render_transcribe(&mut self, ctx: &mut Context, click: (f32, f32, bool)) {
        // The transcription panel has its own way back to Record.
        self.transcribe.render(ctx, click);
        if ui::button("Back to recording", 80.0, 1080.0 - 130.0, 260.0, 48.0, false, click) {
            self.transcribe.leave();
            self.mode = Mode::Record;
        }
    }

    fn render_edit(&mut self, ctx: &mut Context, click: (f32, f32, bool), modal: bool) {
        let (mx, my, pressed) = click;
        let row1 = 64.0 + ui::BELOW_HEADER + 4.0;
        let row2 = row1 + 56.0;
        let mut x = 80.0;
        let sel: Vec<usize> = self.editor.doc.selection.iter().copied().collect();
        let btn = |label: &str, w: f32, primary: bool, x: &mut f32, y: f32| {
            let hit = ui::button(label, *x, y, w, 44.0, primary, click);
            *x += w + 8.0;
            hit
        };

        if btn("New", 80.0, false, &mut x, row1) {
            self.ask(After::New);
        }
        x += 12.0;
        let (can_undo, can_redo) = (self.editor.can_undo(), self.editor.can_redo());
        if btn("Undo", 90.0, false, &mut x, row1) && self.editor.undo() {
            self.dirty = true;
            self.roll.cancel_drag();
        }
        if !can_undo {
            draw_rectangle(x - 98.0, row1, 90.0, 44.0, Color::new(0.0, 0.0, 0.0, 0.5));
        }
        if btn("Redo", 90.0, false, &mut x, row1) && self.editor.redo() {
            self.dirty = true;
            self.roll.cancel_drag();
        }
        if !can_redo {
            draw_rectangle(x - 98.0, row1, 90.0, 44.0, Color::new(0.0, 0.0, 0.0, 0.5));
        }
        x += 12.0;
        if btn("Left hand", 130.0, false, &mut x, row1) && !sel.is_empty() {
            self.apply(Command::SetHand(sel.clone(), course_model::smf::Hand::Left));
        }
        if btn("Right hand", 140.0, false, &mut x, row1) && !sel.is_empty() {
            self.apply(Command::SetHand(sel.clone(), course_model::smf::Hand::Right));
        }
        if btn("Delete", 100.0, false, &mut x, row1) && !sel.is_empty() {
            self.apply(Command::Delete(sel.clone()));
        }
        x += 12.0;
        let quantize_x = x;
        if btn("Quantize", 130.0, self.quantize_menu, &mut x, row1) {
            self.quantize_menu = !self.quantize_menu;
        }
        let snap_label = format!("Snap {}", if self.roll.snap { "on" } else { "off" });
        if btn(&snap_label, 120.0, self.roll.snap, &mut x, row1) {
            self.roll.snap = !self.roll.snap;
        }
        x += 12.0;
        let play_label = if self.playback.is_some() { "Pause" } else { "Play" };
        if btn(play_label, 100.0, true, &mut x, row1) {
            self.toggle_playback(ctx);
        }

        // Second row: tempo, metre, grid.
        let mut x = 80.0;
        ui::body("Tempo", x, row2 + 28.0, 16.0);
        x += 70.0;
        let bpm = self.editor.doc.bpm;
        if btn("-", 44.0, false, &mut x, row2) {
            self.apply(Command::SetTempo((bpm - 1.0).clamp(MIN_BPM, MAX_BPM)));
        }
        ply_fonts::draw_body_centered(&format!("{}", bpm.round() as i32), x + 24.0, row2 + 30.0, 22.0, rgb(colors::ON_SURFACE));
        x += 56.0;
        if btn("+", 44.0, false, &mut x, row2) {
            self.apply(Command::SetTempo((bpm + 1.0).clamp(MIN_BPM, MAX_BPM)));
        }
        x += 16.0;
        for m in Metre::ALL {
            let label = format!("{}/{}", m.numerator(), m.denominator());
            if btn(&label, 60.0, self.editor.doc.metre == m, &mut x, row2) && self.editor.doc.metre != m {
                self.apply(Command::SetMetre(m));
                self.roll.grid = m.default_grid();
            }
        }
        x += 16.0;
        let bar = self.editor.doc.metre.beats_per_bar();
        ui::body(
            &format!(
                "Notes {}   Start bar {:.1}   {}",
                self.editor.doc.notes.len(),
                self.editor.doc.start_marker / bar + 1.0,
                match self.editor.doc.end_marker {
                    Some(e) => format!("End bar {:.1}", e / bar + 1.0),
                    None => "End: last note".to_string(),
                }
            ),
            x,
            row2 + 28.0,
            16.0,
        );
        let mut sx = 1920.0 - 80.0 - 140.0;
        if btn("Save", 140.0, true, &mut sx, row2) {
            self.form = Some(SaveForm::new(&self.title, &self.artist));
        }

        // The roll.
        let input = RollInput {
            mx,
            my,
            pressed,
            down: is_mouse_button_down(MouseButton::Left) && !modal,
            wheel: mouse_wheel().1,
            shift: crate::gfx::shift_down(),
            command: crate::gfx::command_down(),
            active: !modal && !self.quantize_menu && my > ui::HEADER_H,
        };
        if self.roll.interact(&mut self.editor, input) {
            self.dirty = true;
        }
        let beat = self.playback.as_ref().map(|p| p.beat_at(Instant::now()));
        self.roll.draw(&self.editor.doc, beat);

        // The quantize menu, over the roll's toolbar.
        if self.quantize_menu {
            let mut my_y = row1 + 48.0;
            let mut chosen = None;
            for g in Grid::ALL {
                let label = match g {
                    Grid::Quarter => "1/4",
                    Grid::Eighth => "1/8",
                    Grid::Sixteenth => "1/16",
                    Grid::TripletEighth => "1/8 triplet",
                };
                if ui::button(label, quantize_x, my_y, 160.0, 40.0, self.roll.grid == g, click) {
                    chosen = Some(g);
                }
                my_y += 42.0;
            }
            if let Some(g) = chosen {
                self.roll.grid = g;
                self.apply(Command::Quantize { ids: sel, grid: g });
                self.quantize_menu = false;
            } else if pressed {
                self.quantize_menu = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leave_prompt_states() {
        assert_eq!(leave_prompt(false, After::New), DraftPrompt::None);
        assert_eq!(leave_prompt(true, After::New), DraftPrompt::ConfirmDiscard(After::New));
    }

    #[test]
    fn a_waiting_draft_blocks_everything_until_chosen() {
        let path = PathBuf::from("a.mid");
        // Entered with a draft: blocked, and the requested recording is not opened.
        let mut g = DraftGuard::new(Some(EditDoc::default()), Some(path.clone()));
        assert!(g.blocked());
        assert_eq!(g.open_now(), None);
        assert!(g.blocked(), "asking again (Escape, a click elsewhere) changes nothing");
        // Discard unblocks and yields the recording that was asked for.
        assert_eq!(g.discard(), Some(path.clone()));
        assert!(!g.blocked());
        // Resume hands the draft over and drops the request.
        let mut g = DraftGuard::new(Some(EditDoc::default()), Some(path.clone()));
        assert!(g.resume().is_some());
        assert!(!g.blocked() && g.open_now().is_none());
        // No draft: the recording opens right away.
        let mut g = DraftGuard::new(None, Some(path.clone()));
        assert_eq!(g.open_now(), Some(path));
    }

    #[test]
    fn a_title_change_does_not_overwrite_the_old_file() {
        let cur = PathBuf::from("song-2.mid");
        assert_eq!(save_target(Some(&cur), "Song", " Song "), SaveTarget::Replace(cur.clone()));
        assert_eq!(save_target(Some(&cur), "Song", "Other"), SaveTarget::New);
        assert_eq!(save_target(None, "", "Song"), SaveTarget::New);
    }

    fn panel() -> transcribe::TranscribePanel {
        transcribe::TranscribePanel::with_tap(devices::mic::AudioTap::new(), None)
    }

    fn scene_in(dir: &std::path::Path, draft: Option<EditDoc>, open: Option<PathBuf>) -> CreateScene {
        CreateScene::build(Some(dir.to_path_buf()), draft, open, panel())
    }

    fn note_doc() -> EditDoc {
        let note = course_model::smf::LessonNote {
            hand: course_model::smf::Hand::Right,
            pitch: 60,
            start_beats: 0.0,
            len_beats: 1.0,
            velocity: 90,
        };
        EditDoc { notes: vec![note], ..EditDoc::default() }
    }

    #[test]
    fn a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop() {
        use midi_file::midly::num::u7;
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        scene.settings = RecordSettings { input: record::Input::Microphone, bpm: 120.0, metre: Metre::SixEight, metronome: false, count_in: false };
        let t0 = Instant::now();
        assert!(scene.begin_take(t0));
        let take = scene.take.as_ref().unwrap();
        assert_eq!((take.input(), take.bpm(), take.metre()), (record::Input::Microphone, 120.0, Metre::SixEight));
        scene.sync_nav_lock();
        assert!(crate::ui::shell::nav_locked(), "locked from the count-in");

        // Stop with nothing played: the page stays on the landing and the lock opens.
        let (_, recorded) = scene.end_take(t0 + Duration::from_secs(1)).unwrap();
        assert!(!recorded && scene.mode == Mode::Record);
        scene.sync_nav_lock();
        assert!(!crate::ui::shell::nav_locked(), "unlocked after Stop");

        // Stop after playing: the take opens in the editor, unsaved.
        scene.settings = RecordSettings { input: record::Input::Keyboard, count_in: false, ..RecordSettings::default() };
        let t0 = Instant::now();
        scene.begin_take(t0);
        let on = MidiMessage::NoteOn { key: u7::new(60), vel: u7::new(90) };
        let off = MidiMessage::NoteOff { key: u7::new(60), vel: u7::new(0) };
        scene.handle_midi_event_stamped(0, &on, t0 + Duration::from_millis(100), 0.0, false);
        scene.handle_midi_event_stamped(0, &off, t0 + Duration::from_millis(600), 0.0, false);
        let (_, recorded) = scene.end_take(t0 + Duration::from_secs(1)).unwrap();
        assert!(recorded && scene.mode == Mode::Edit && scene.dirty && scene.take.is_none());
        scene.sync_nav_lock();
        assert!(!crate::ui::shell::nav_locked());
    }

    #[test]
    fn dropping_the_page_releases_the_sidebar() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        scene.begin_take(Instant::now());
        scene.sync_nav_lock();
        assert!(crate::ui::shell::nav_locked());
        drop(scene);
        assert!(!crate::ui::shell::nav_locked());
    }

    #[test]
    fn escape_does_nothing_during_a_take_and_goes_back_on_the_landing() {
        use crate::ui::kit::focus::consume_unclaimed;
        use crate::ui::kit::testing::{frame, keys};
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        let escape_left_for_back = |scene: &CreateScene| {
            let mut left = false;
            frame(keys(&[KeyCode::Escape]), || {
                scene.swallow_escape();
                // What `app.rs` does after the scene rendered.
                left = consume_unclaimed(KeyCode::Escape);
            });
            left
        };
        assert!(escape_left_for_back(&scene), "the landing leaves Escape to the shell's Back");
        scene.begin_take(Instant::now());
        assert!(!escape_left_for_back(&scene), "a take swallows it");
        crate::ui::kit::reset();
    }

    #[test]
    fn a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), Some(note_doc()), Some(PathBuf::from("a.mid")));
        assert!(scene.guard.blocked());
        assert!(!scene.begin_take(Instant::now()) && scene.take.is_none());
        assert_eq!(scene.guard.discard(), Some(PathBuf::from("a.mid")));
        assert!(scene.begin_take(Instant::now()) && scene.take.is_some());
    }

    #[test]
    fn the_roll_keys_are_off_while_a_dialog_has_the_keyboard() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        assert!(!scene.roll_shortcuts_on(), "not in the editor");
        scene.mode = Mode::Edit;
        assert!(scene.roll_shortcuts_on());
        scene.form = Some(SaveForm::new("", ""));
        assert!(!scene.roll_shortcuts_on(), "Space and Delete belong to the Save dialog's text");
        scene.form = None;
        scene.prompt = DraftPrompt::ConfirmDiscard(After::New);
        assert!(!scene.roll_shortcuts_on());
    }

    #[test]
    fn open_in_library_asks_the_library_for_recordings_once() {
        let mut pending = None;
        assert!(matches!(library_event(&mut pending), NeothesiaEvent::ShowSongLibrary(None)));
        assert_eq!(crate::scene::library::query::take_pending_source(&mut pending), Some(Source::Recordings));
        assert_eq!(crate::scene::library::query::take_pending_source(&mut pending), None);
    }

    #[test]
    fn a_running_take_locks_the_landing_links_and_modes() {
        let pending_source = |take: bool, share: bool, settings: bool, library: bool| {
            let mut pending = None;
            let path = share.then(|| PathBuf::from("a.mid"));
            (leave_event(take, settings, path, library, &mut pending), pending)
        };
        for (share, settings, library) in [(false, false, true), (true, false, false), (false, true, false)] {
            let (event, pending) = pending_source(true, share, settings, library);
            assert!(event.is_none() && pending.is_none(), "{share} {settings} {library}: nothing leaves mid-take");
            assert!(pending_source(false, share, settings, library).0.is_some(), "and it does once the take is over");
        }

        // The cards draw off while a take runs, so a click on a row or a link is not even reported.
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        scene.recordings = view::tests::rows(2);
        scene.begin_take(Instant::now());
        crate::ui::kit::reset();
        let content = Rect::new(300.0, 0.0, 1620.0, crate::gfx::VIRTUAL_H);
        let l = view::landing_layout(content, false, 2);
        let click = |scene: &mut CreateScene, r: Rect| {
            use crate::ui::kit::testing::{frame, press, release};
            let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            let inputs = Inputs { keyboard: true, microphone: true };
            let mut out = view::Outcome::default();
            for input in [press(x, y), release(x, y)] {
                frame(input, || out = scene.draw_record(inputs, 0.0, true, Instant::now(), content));
            }
            out
        };
        let row = view::row_parts(view::row_rects(&l)[0], true);
        for r in [view::library_link_rect(&l), row.edit, view::tx_parts(l.transcribe, Some(1)).button, view::roll_button(l.empty_roll)] {
            assert_eq!(click(&mut scene, r), view::Outcome::default());
        }
        let out = click(&mut scene, row.more);
        assert_eq!(out, view::Outcome::default());
        assert!(!scene.ui.overlays.is_open() && scene.mode == Mode::Record);
        crate::ui::kit::reset();
    }

    #[test]
    fn my_recordings_are_read_when_the_page_is_built_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        for (title, artist) in [("Ode to Joy", Some("Beethoven")), ("Greensleeves", None)] {
            store::save(dir.path(), &note_doc(), title, artist, SaveTarget::New).unwrap();
        }
        let scene = scene_in(dir.path(), None, None);
        let titles: Vec<_> = scene.recordings.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles.len(), 2);
        assert!(titles.contains(&"Ode to Joy") && titles.contains(&"Greensleeves"), "{titles:?}");
        let row = scene.recordings.iter().find(|r| r.title == "Ode to Joy").unwrap();
        assert_eq!((row.subtitle.as_str(), row.length.as_str()), ("Beethoven", "0:01"));
        assert_eq!(row.edited, "Edited today");
    }

    #[test]
    fn page_sounds_are_registered_with_the_mic_guard() {
        use midi_file::midly::num::u7;
        let conn = crate::output_manager::OutputConnection::DummyOutput;
        let click = MidiMessage::NoteOn { key: u7::new(96), vel: u7::new(110) };
        send_tracked(&conn, record::CLICK_CHANNEL, click);
        let now = crate::mic_filter::now_secs();
        assert!(crate::mic_filter::with_sounding(|s| s.is_guarded(96, now, 0.1)));
    }
}
