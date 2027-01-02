//! The Create page: record a take, fix it in a piano roll, save it as a MIDI file in
//! "My recordings".

mod data;
mod editor;
pub(crate) mod kids;
mod piano_roll;
mod record;
mod save_form;
mod transcribe;
mod transcribe_view;
mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use platform::time::{Duration, Instant, SystemTime};
use std::path::PathBuf;

use midi_file::midly::MidiMessage;

use crate::NeothesiaEvent;
use crate::community::server_url::server_url;
use crate::community::share::ShareTarget;
use crate::context::Context;
use crate::create::doc::{Command, EditDoc, Editor, MAX_BPM, MIN_BPM};
use crate::create::store::{self, SaveError, SaveTarget};
use crate::create::take::Metre;
use crate::gfx::prelude::*;
use crate::output_manager::OutputConnection;
use crate::scene::library::query::Source;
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

/// The question the page is asking about an unsaved recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftPrompt {
    None,
    /// "Discard unsaved recording?", asked by the banner's Discard.
    ConfirmDiscard,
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
        if self.blocked() {
            None
        } else {
            self.open.take()
        }
    }
}

/// Whether saving writes over the file being edited: only when the title is unchanged (it is
/// the same recording). A new title goes through the name rules and keeps the old file.
pub fn save_target(
    current: Option<&std::path::Path>,
    loaded_title: &str,
    new_title: &str,
) -> SaveTarget {
    match current {
        Some(path) if loaded_title.trim() == new_title.trim() => {
            SaveTarget::Replace(path.to_path_buf())
        }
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
        MidiMessage::NoteOn {
            key,
            vel: vel.into(),
        }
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
        return Some(NeothesiaEvent::ShowSettingsSection(
            crate::scene::settings::SettingsSection::Devices,
        ));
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

/// What the editor asked for that needs the output or a change of page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct EditAct {
    back: bool,
    play: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Record,
    Edit,
    Transcribe,
}

/// What the Transcribe panel does this frame, from where the player is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TxTick {
    /// Nothing: the editor is up, and its edits are never replaced by a finished job.
    Idle,
    /// The landing only reads the balance.
    Balance,
    /// The landing follows a job that is still going after Back.
    Follow,
    /// The page itself.
    Page,
}

fn tx_tick(mode: Mode, take_running: bool, draft_waiting: bool, keeps_running: bool) -> TxTick {
    match mode {
        Mode::Transcribe if !take_running => TxTick::Page,
        Mode::Record if keeps_running && !take_running && !draft_waiting => TxTick::Follow,
        Mode::Record => TxTick::Balance,
        _ => TxTick::Idle,
    }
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
    /// What the Transcribe page chose in `render`; `update` carries it out.
    tx_out: transcribe_view::TxOutcome,
    /// Edits since the last save or open.
    dirty: bool,
    /// The file being edited, when the recording came from one.
    current: Option<PathBuf>,
    title: String,
    artist: String,
    dir: Option<PathBuf>,
    last_draft: Instant,
    /// When the draft was last written, for "draft saved n s ago".
    draft_written: Option<Instant>,
    /// Back left the editor with edits: the editor stays as it is behind the "Unsaved recording
    /// waiting" banner, and Resume returns to it.
    parked: bool,
    /// What the editor asked for in `render` and `update` carries out (it needs the output).
    edit_act: EditAct,
    ui: view::CreateUi,
    /// The files in My recordings, newest first; read when the page is built and after a save.
    recordings: Vec<RecordingRowView>,
    /// What `render` saw the player choose; `update` acts on it (nothing touches the disk in
    /// `render`).
    outcome: view::Outcome,
    form_action: FormAction,
    discard: Option<view::Discard>,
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
    fn build(
        dir: Option<PathBuf>,
        found_draft: Option<EditDoc>,
        open: Option<PathBuf>,
        transcribe: transcribe::TranscribePanel,
    ) -> Self {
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
            tx_out: transcribe_view::TxOutcome::default(),
            dirty: false,
            current: None,
            title: String::new(),
            artist: String::new(),
            dir,
            last_draft: Instant::now(),
            draft_written: None,
            parked: false,
            edit_act: EditAct::default(),
            ui: view::CreateUi::default(),
            recordings: Vec::new(),
            outcome: view::Outcome::default(),
            form_action: FormAction::None,
            discard: None,
            conn: None,
        };
        scene.refresh_recordings();
        scene
    }

    fn refresh_recordings(&mut self) {
        let entries = self
            .dir
            .as_deref()
            .map(store::list_recordings)
            .unwrap_or_default();
        self.recordings = data::recording_rows(&entries, data::local_date(SystemTime::now()));
    }

    fn open_file(&mut self, ctx: &mut Context, path: PathBuf) {
        match store::open(&path) {
            Ok(doc) => {
                let meta = store::read_meta(&path);
                self.title = meta
                    .as_ref()
                    .and_then(|m| m.title.clone())
                    .unwrap_or_default();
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
        self.draft_written = None;
        self.parked = false;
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
        self.draft_written = None;
        self.parked = false;
        self.refresh_recordings();
    }

    /// Back from the editor to the landing. Edits stay as the draft (written now, while the
    /// page is still in Edit), and the landing offers them back; with nothing to keep the
    /// editor simply closes. The caller has stopped playback.
    fn leave_editor(&mut self) {
        self.roll.cancel_drag();
        self.form = None;
        if self.dirty && !self.guard.blocked() {
            self.write_draft_if_dirty();
            self.guard = DraftGuard::new(Some(self.editor.doc.clone()), None);
            self.parked = true;
            self.mode = Mode::Record;
        } else {
            self.new_recording();
        }
    }

    fn send(ctx: &Context, channel: u8, message: MidiMessage) {
        send_tracked(ctx.output_manager.connection(), channel, message);
    }

    fn send_note(ctx: &Context, channel: u8, pitch: u8, vel: u8, on: bool) {
        Self::send(ctx, channel, note_message(pitch, vel, on));
    }

    fn inputs(ctx: &Context) -> Inputs {
        Inputs::from_devices(
            &ctx.midi_input.devices(),
            &ctx.midi_input.microphone_status(),
        )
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
        let Some((clicks, recorded)) = self.end_take(Instant::now()) else {
            return;
        };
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
                let doc = EditDoc {
                    notes,
                    bpm: fin.bpm,
                    metre: fin.metre,
                    ..EditDoc::default()
                };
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
            self.playback = Some(Playback::new(
                &self.editor.doc,
                self.roll.cursor,
                Instant::now(),
            ));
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
            self.draft_written = Some(Instant::now());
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
        let (Some(dir), Some(form)) = (self.dir.clone(), self.form.as_mut()) else {
            return;
        };
        let title = form.title.text.trim().to_string();
        let artist = form.artist_text();
        let target =
            target.unwrap_or_else(|| save_target(self.current.as_deref(), &self.title, &title));
        match store::save(&dir, &self.editor.doc, &title, artist.as_deref(), target) {
            Ok(path) => {
                self.current = Some(path);
                self.title = title;
                self.artist = artist.unwrap_or_default();
                self.dirty = false;
                self.draft_written = None;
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
                self.editor = Editor::new(EditDoc {
                    notes,
                    bpm: fin.bpm,
                    metre: fin.metre,
                    ..EditDoc::default()
                });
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

        if self.roll_keys_live(crate::ui::kit::focus::text_focused()) {
            let command = crate::gfx::command_down();
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
                && !self.editor.doc.selection.is_empty()
            {
                let ids = self.editor.doc.selection.iter().copied().collect();
                self.apply(Command::Delete(ids));
            }
            if command && is_key_pressed(KeyCode::Z) {
                let moved = if crate::gfx::shift_down() {
                    self.editor.redo()
                } else {
                    self.editor.undo()
                };
                self.dirty |= moved;
                self.roll.cancel_drag();
            }
        }

        // Escape: the dialogs and menus close on it in `render`, a running take ignores it, and
        // the editor and Transcribe go back to the landing (also in `render`). The landing goes
        // Back through the shell.
        let act = std::mem::take(&mut self.edit_act);
        if self.mode == Mode::Edit && self.take.is_none() {
            if act.play {
                self.toggle_playback(ctx);
            }
            if act.back {
                self.stop_playback(ctx);
                self.leave_editor();
            }
        }

        self.apply_answers(ctx);
        let out = std::mem::take(&mut self.outcome);
        let event = self.act(ctx, out);

        self.update_transcribe(ctx);

        self.write_draft_if_due(now);

        if event.is_some() {
            self.before_leave(ctx);
        }
        event
    }

    fn render(&mut self, ctx: &mut Context) {
        self.swallow_escape();
        // An open menu or dialog takes Escape before the page does.
        let closed = self.ui.overlays.handle_escape();
        let content = content_rect();
        let mut out = view::Outcome::default();
        match self.mode {
            Mode::Record => out = self.render_record(ctx, content),
            Mode::Edit => self.render_edit(content),
            Mode::Transcribe => self.render_transcribe(content),
        }
        self.ask_discard(&mut out);
        // Then the editor and Transcribe take it: back to the landing, unless something else
        // asked for it.
        self.editor_escape(closed);
        self.transcribe_escape(closed);
        self.editor_space();
        if let Some(form) = &mut self.form {
            let action = view::save_dialog(form);
            if action != FormAction::None {
                self.form_action = action;
            }
        }
        if self.mode == Mode::Transcribe {
            self.transcribe.render_dialogs(ctx);
        }
        self.finish_overlays(out);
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

    /// Delete and undo, read outside the kit frame: also off while a kit text field has focus.
    fn roll_keys_live(&self, text_focused: bool) -> bool {
        self.roll_shortcuts_on() && !text_focused
    }

    /// The banner's Discard asks first: nothing is discarded until the confirm says so.
    fn ask_discard(&mut self, out: &mut view::Outcome) {
        if std::mem::take(&mut out.discard_draft) && self.prompt == DraftPrompt::None {
            self.prompt = DraftPrompt::ConfirmDiscard;
            self.ui.ask_discard();
        }
    }

    /// The confirm's answer: "Discard" goes on to discard the draft (in `act`), "Keep editing"
    /// and Escape leave the banner as it is.
    fn answer_discard(&mut self) {
        match self.discard.take() {
            Some(view::Discard::Confirmed) => {
                self.prompt = DraftPrompt::None;
                self.outcome.discard_draft = true;
            }
            Some(view::Discard::Kept) => self.prompt = DraftPrompt::None,
            None => {}
        }
    }

    /// The overlays drawn last (row menu, discard confirm); what they chose is kept for `update`.
    fn finish_overlays(&mut self, mut out: view::Outcome) {
        if let Some(answer) = view::overlays(&mut self.ui, &mut out) {
            self.discard = Some(answer);
        }
        self.outcome.absorb(out);
    }

    /// What the dialogs answered in `render`, now that the disk may be touched.
    fn apply_answers(&mut self, ctx: &mut Context) {
        self.answer_discard();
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

    /// Resume: the draft opens in the editor. After Back the editor is as it was, with its
    /// undo history; a draft found on disk is loaded.
    fn resume_draft(&mut self) {
        let Some(doc) = self.guard.resume() else {
            return;
        };
        if self.parked {
            self.parked = false;
            self.mode = Mode::Edit;
        } else {
            self.load_doc(doc);
            self.dirty = true;
        }
    }

    /// Discard: the draft goes, and so do the edits parked behind it. Returns the recording
    /// that was asked for when the page was entered, to open now.
    fn discard_waiting_draft(&mut self) -> Option<PathBuf> {
        let open = self.guard.discard();
        if let Some(dir) = &self.dir {
            store::clear_draft(dir);
        }
        if self.parked {
            self.new_recording();
        }
        open
    }

    /// "Create · draft saved 8 s ago", "Create · not saved yet", or "Create" for a recording
    /// opened from a file and not edited since.
    fn overline(&self, now: Instant) -> String {
        data::editor_overline(
            self.draft_written
                .map(|t| now.saturating_duration_since(t).as_secs()),
            self.current.is_some() && !self.dirty,
        )
    }

    /// Space plays or pauses, unless a focused widget took it: a text field types it, a focused
    /// button presses itself. Read after the page drew, inside the kit frame.
    fn editor_space(&mut self) {
        if self.roll_shortcuts_on() && crate::ui::kit::focus::consume(KeyCode::Space) {
            self.edit_act.play = true;
        }
    }

    /// Escape in the editor goes back to the landing, unless a menu or dialog took it.
    fn editor_escape(&mut self, closed_an_overlay: bool) {
        if self.mode == Mode::Edit
            && !closed_an_overlay
            && self.form.is_none()
            && self.prompt == DraftPrompt::None
            && !self.ui.overlays.is_open()
            && crate::ui::kit::focus::consume_unclaimed(KeyCode::Escape)
        {
            self.edit_act.back = true;
        }
    }

    /// What the landing asked for. A waiting draft keeps Record, Empty roll, Edit and
    /// Transcribe off until it is resumed or discarded.
    fn act(&mut self, ctx: &mut Context, out: view::Outcome) -> Option<NeothesiaEvent> {
        if out.stop {
            self.stop_take(ctx);
        }
        if out.resume {
            self.resume_draft();
        }
        if out.discard_draft
            && let Some(path) = self.discard_waiting_draft()
        {
            self.open_file(ctx, path);
        }
        if !self.guard.blocked() && self.take.is_none() {
            if out.record {
                self.start_take(ctx);
            } else if out.empty_roll {
                let doc = EditDoc {
                    bpm: self.settings.bpm,
                    metre: self.settings.metre,
                    ..EditDoc::default()
                };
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
        if out.kids && self.take.is_none() {
            return Some(NeothesiaEvent::ShowKidsEditor(None));
        }
        leave_event(
            self.take.is_some(),
            out.open_settings,
            out.share,
            out.library,
            &mut ctx.pending_library_source,
        )
    }

    fn render_record(&mut self, ctx: &mut Context, content: Rect) -> view::Outcome {
        let mic = record::mic_meter(ctx.midi_input.microphone_level_db());
        self.draw_record(
            Self::inputs(ctx),
            mic,
            server_url().is_some(),
            Instant::now(),
            content,
        )
    }

    /// The landing, from what `render_record` read of the app.
    fn draw_record(
        &mut self,
        inputs: Inputs,
        mic: f32,
        server: bool,
        now: Instant,
        content: Rect,
    ) -> view::Outcome {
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

    /// The Transcribe page, from what the panel knows of the audio and the account.
    fn render_transcribe(&mut self, content: Rect) {
        let card = data::tx_card(self.transcribe.state(), &self.transcribe);
        let file = self.transcribe.audio_name();
        let props = transcribe_view::TxProps {
            card: &card,
            unavailable: self.transcribe.unavailable(),
            balance: self.transcribe.balance_minutes(),
            packs: self.transcribe.packs(),
            packs_open: self.transcribe.packs_open(),
            file: &file,
            imported: self.transcribe.imported_file(),
            can_cancel: self.transcribe.cancellable(),
            can_retry: self.transcribe.can_retry(),
        };
        self.tx_out = transcribe_view::draw(&props, content);
    }

    /// Escape on the Transcribe page goes back to the landing, unless a menu or a dialog (the
    /// nickname dialog included) took it.
    fn transcribe_escape(&mut self, closed_an_overlay: bool) {
        if self.mode == Mode::Transcribe
            && !closed_an_overlay
            && self.form.is_none()
            && self.prompt == DraftPrompt::None
            && !self.ui.overlays.is_open()
            && !self.transcribe.dialog_open()
            && crate::ui::kit::focus::consume_unclaimed(KeyCode::Escape)
        {
            self.tx_out.back = true;
        }
    }

    /// Back from Transcribe: the landing, in the same scene. A job that is running carries on.
    fn leave_transcribe(&mut self) {
        self.transcribe.leave();
        self.mode = Mode::Record;
    }

    /// What the Transcribe panel does this frame; a finished job opens in the editor.
    fn update_transcribe(&mut self, ctx: &mut Context) {
        let tick = tx_tick(
            self.mode,
            self.take.is_some(),
            self.guard.blocked(),
            self.transcribe.keeps_running(),
        );
        match tick {
            TxTick::Idle => {}
            TxTick::Balance => self.transcribe.update_balance(ctx),
            TxTick::Follow | TxTick::Page => {
                if let Some(doc) = self.transcribe.update(ctx, tick == TxTick::Page) {
                    self.load_doc(doc);
                    self.dirty = true;
                    self.title.clear();
                    self.artist.clear();
                    self.write_draft_if_dirty();
                }
            }
        }
        let out = std::mem::take(&mut self.tx_out);
        if self.mode == Mode::Transcribe {
            if out.back {
                self.leave_transcribe();
            } else {
                for request in self.transcribe.act(&out) {
                    ctx.community.submit(request);
                }
            }
        }
        if let Some(message) = self.transcribe.take_message() {
            ctx.toast.show(message);
        }
    }

    /// The editor: the top bar and toolbar on the kit, the roll on its dark stage, the legend.
    fn render_edit(&mut self, content: Rect) {
        let status = editor::status_of(&self.editor.doc);
        let lay = editor::editor_layout(content, &status);
        let now = Instant::now();
        let overline = self.overline(now);
        let doc = &self.editor.doc;
        let props = editor::EditProps {
            overline: &overline,
            title: &self.title,
            can_undo: self.editor.can_undo(),
            can_redo: self.editor.can_redo(),
            playing: self.playback.is_some(),
            can_play: !doc.notes.is_empty(),
            hand: editor::selection_hand(doc),
            has_selection: !doc.selection.is_empty(),
            grid: self.roll.grid,
            snap: self.roll.snap,
            bpm: doc.bpm,
            metre: doc.metre,
            status: &status,
        };
        let out = editor::draw(&mut self.ui.overlays, &props, &lay);

        // The roll reads the mouse itself, and stays quiet under a dialog or an open menu.
        self.roll.set_rect(lay.roll);
        let (mx, my) = vmouse();
        let modal =
            self.prompt != DraftPrompt::None || self.form.is_some() || self.ui.overlays.is_open();
        let input = RollInput {
            mx,
            my,
            pressed: is_mouse_button_pressed(MouseButton::Left) && !modal,
            down: is_mouse_button_down(MouseButton::Left) && !modal,
            wheel: mouse_wheel().1,
            shift: crate::gfx::shift_down(),
            command: crate::gfx::command_down(),
            active: !modal,
        };
        if self.roll.interact(&mut self.editor, input) {
            self.dirty = true;
        }
        let beat = self.playback.as_ref().map(|p| p.beat_at(now));
        self.roll.draw(&self.editor.doc, beat);

        self.apply_edit(out);
    }

    /// What the toolbar and top bar chose. Edits apply now; playing and leaving wait for `update`.
    fn apply_edit(&mut self, out: editor::EditOutcome) {
        let selection: Vec<usize> = self.editor.doc.selection.iter().copied().collect();
        if out.undo && self.editor.undo() {
            self.dirty = true;
            self.roll.cancel_drag();
        }
        if out.redo && self.editor.redo() {
            self.dirty = true;
            self.roll.cancel_drag();
        }
        if let Some(hand) = out.set_hand
            && !selection.is_empty()
            && editor::selection_hand(&self.editor.doc) != Some(hand)
        {
            self.apply(Command::SetHand(selection.clone(), hand));
        }
        if out.delete && !selection.is_empty() {
            self.apply(Command::Delete(selection.clone()));
        }
        if let Some(grid) = out.quantize {
            self.roll.grid = grid;
            self.apply(Command::Quantize {
                ids: selection,
                grid,
            });
        }
        if let Some(on) = out.snap {
            self.roll.snap = on;
        }
        if let Some(bpm) = out.tempo {
            self.apply(Command::SetTempo(bpm.clamp(MIN_BPM, MAX_BPM)));
        }
        if let Some(metre) = out.metre {
            self.apply(Command::SetMetre(metre));
            self.roll.grid = metre.default_grid();
        }
        if out.save {
            self.form = Some(SaveForm::new(&self.title, &self.artist));
        }
        self.edit_act.play |= out.play;
        self.edit_act.back |= out.back;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::input::FrameInput;

    #[test]
    fn a_waiting_draft_blocks_everything_until_chosen() {
        let path = PathBuf::from("a.mid");
        // Entered with a draft: blocked, and the requested recording is not opened.
        let mut g = DraftGuard::new(Some(EditDoc::default()), Some(path.clone()));
        assert!(g.blocked());
        assert_eq!(g.open_now(), None);
        assert!(
            g.blocked(),
            "asking again (Escape, a click elsewhere) changes nothing"
        );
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
        assert_eq!(
            save_target(Some(&cur), "Song", " Song "),
            SaveTarget::Replace(cur.clone())
        );
        assert_eq!(save_target(Some(&cur), "Song", "Other"), SaveTarget::New);
        assert_eq!(save_target(None, "", "Song"), SaveTarget::New);
    }

    fn panel() -> transcribe::TranscribePanel {
        transcribe::TranscribePanel::with_tap(devices::mic::AudioTap::new(), None)
    }

    fn scene_in(
        dir: &std::path::Path,
        draft: Option<EditDoc>,
        open: Option<PathBuf>,
    ) -> CreateScene {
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
        EditDoc {
            notes: vec![note],
            ..EditDoc::default()
        }
    }

    #[test]
    fn a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop() {
        use midi_file::midly::num::u7;
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        scene.settings = RecordSettings {
            input: record::Input::Microphone,
            bpm: 120.0,
            metre: Metre::SixEight,
            metronome: false,
            count_in: false,
        };
        let t0 = Instant::now();
        assert!(scene.begin_take(t0));
        let take = scene.take.as_ref().unwrap();
        assert_eq!(
            (take.input(), take.bpm(), take.metre()),
            (record::Input::Microphone, 120.0, Metre::SixEight)
        );
        scene.sync_nav_lock();
        assert!(crate::ui::shell::nav_locked(), "locked from the count-in");

        // Stop with nothing played: the page stays on the landing and the lock opens.
        let (_, recorded) = scene.end_take(t0 + Duration::from_secs(1)).unwrap();
        assert!(!recorded && scene.mode == Mode::Record);
        scene.sync_nav_lock();
        assert!(!crate::ui::shell::nav_locked(), "unlocked after Stop");

        // Stop after playing: the take opens in the editor, unsaved.
        scene.settings = RecordSettings {
            input: record::Input::Keyboard,
            count_in: false,
            ..RecordSettings::default()
        };
        let t0 = Instant::now();
        scene.begin_take(t0);
        let on = MidiMessage::NoteOn {
            key: u7::new(60),
            vel: u7::new(90),
        };
        let off = MidiMessage::NoteOff {
            key: u7::new(60),
            vel: u7::new(0),
        };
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
        assert!(
            escape_left_for_back(&scene),
            "the landing leaves Escape to the shell's Back"
        );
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
        assert!(
            !scene.roll_shortcuts_on(),
            "Space and Delete belong to the Save dialog's text"
        );
        scene.form = None;
        scene.prompt = DraftPrompt::ConfirmDiscard;
        assert!(!scene.roll_shortcuts_on());
    }

    #[test]
    fn open_settings_opens_the_devices_section() {
        let mut pending = None;
        let event = leave_event(false, true, None, false, &mut pending);
        assert!(matches!(
            event,
            Some(NeothesiaEvent::ShowSettingsSection(
                crate::scene::settings::SettingsSection::Devices
            ))
        ));
    }

    #[test]
    fn open_in_library_asks_the_library_for_recordings_once() {
        let mut pending = None;
        assert!(matches!(
            library_event(&mut pending),
            NeothesiaEvent::ShowSongLibrary(None)
        ));
        assert_eq!(
            crate::scene::library::query::take_pending_source(&mut pending),
            Some(Source::Recordings)
        );
        assert_eq!(
            crate::scene::library::query::take_pending_source(&mut pending),
            None
        );
    }

    #[test]
    fn a_running_take_locks_the_landing_links_and_modes() {
        let pending_source = |take: bool, share: bool, settings: bool, library: bool| {
            let mut pending = None;
            let path = share.then(|| PathBuf::from("a.mid"));
            (
                leave_event(take, settings, path, library, &mut pending),
                pending,
            )
        };
        for (share, settings, library) in [
            (false, false, true),
            (true, false, false),
            (false, true, false),
        ] {
            let (event, pending) = pending_source(true, share, settings, library);
            assert!(
                event.is_none() && pending.is_none(),
                "{share} {settings} {library}: nothing leaves mid-take"
            );
            assert!(
                pending_source(false, share, settings, library).0.is_some(),
                "and it does once the take is over"
            );
        }

        // The cards draw off while a take runs, so a click on a row or a link is not even reported.
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        scene.recordings = view::tests::rows(2);
        scene.begin_take(Instant::now());
        crate::ui::kit::reset();
        let content = Rect::new(300.0, 0.0, 1620.0, crate::gfx::VIRTUAL_H);
        let l = view::landing_layout(content, false, 2, Some(42));
        let click = |scene: &mut CreateScene, r: Rect| {
            use crate::ui::kit::testing::{frame, press, release};
            let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            let inputs = Inputs {
                keyboard: true,
                microphone: true,
            };
            let mut out = view::Outcome::default();
            for input in [press(x, y), release(x, y)] {
                frame(input, || {
                    out = scene.draw_record(inputs, 0.0, true, Instant::now(), content)
                });
            }
            out
        };
        let row = view::row_parts(view::row_rects(&l)[0], true);
        for r in [
            view::library_link_rect(&l),
            row.edit,
            view::tx_parts(l.transcribe, Some(1)).button,
            view::roll_button(l.empty_roll),
        ] {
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
        assert!(
            titles.contains(&"Ode to Joy") && titles.contains(&"Greensleeves"),
            "{titles:?}"
        );
        let row = scene
            .recordings
            .iter()
            .find(|r| r.title == "Ode to Joy")
            .unwrap();
        assert_eq!(
            (row.subtitle.as_str(), row.length.as_str()),
            ("Beethoven", "0:01")
        );
        assert_eq!(row.edited, "Edited today");
    }

    fn editing(dir: &std::path::Path) -> CreateScene {
        let mut scene = scene_in(dir, None, None);
        scene.load_doc(note_doc());
        scene
    }

    #[test]
    fn space_toggles_play_only_when_no_text_field_has_focus() {
        use crate::ui::kit::testing::{frame, keys, press, release};
        use crate::ui::kit::text_input::{TextInput, text_field};
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        let space = || keys(&[KeyCode::Space]);
        crate::ui::kit::reset();
        assert!(
            scene.roll_keys_live(crate::ui::kit::focus::text_focused()),
            "nothing has focus"
        );
        frame(space(), || scene.editor_space());
        assert!(scene.edit_act.play, "Space plays with nothing focused");
        scene.edit_act = EditAct::default();

        // A kit text field takes the keyboard: Space and Delete are its text.
        let field = Rect::new(10.0, 10.0, 300.0, 48.0);
        let (id, mut text) = (
            crate::ui::kit::WidgetId::new("field"),
            TextInput::new(20, ""),
        );
        let draw = |text: &mut TextInput| {
            text_field(id, field, text, None, true);
        };
        for input in [
            FrameInput::default(),
            press(20.0, 30.0),
            release(20.0, 30.0),
        ] {
            frame(input, || draw(&mut text));
        }
        assert!(crate::ui::kit::focus::text_focused());
        assert!(
            !scene.roll_keys_live(crate::ui::kit::focus::text_focused()),
            "a focused text field owns Delete and undo"
        );
        frame(space(), || {
            draw(&mut text);
            scene.editor_space();
        });
        assert!(!scene.edit_act.play, "a focused text field owns Space");

        // Only the editor reads the keys, and not under a dialog.
        crate::ui::kit::reset();
        let mut landing = scene_in(dir.path(), None, None);
        frame(space(), || landing.editor_space());
        assert!(!landing.edit_act.play && !landing.roll_keys_live(false));
        landing.mode = Mode::Edit;
        landing.form = Some(SaveForm::new("", ""));
        frame(space(), || landing.editor_space());
        assert!(!landing.edit_act.play && !landing.roll_keys_live(false));
        crate::ui::kit::reset();
    }

    #[test]
    fn back_returns_to_the_landing_and_keeps_edits_as_the_draft() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        scene.apply(Command::SetTempo(90.0));
        assert!(scene.dirty);
        scene.leave_editor();
        assert_eq!(scene.mode, Mode::Record, "the same scene, the landing");
        assert!(
            store::read_draft(dir.path()).is_some_and(|d| d.bpm == 90.0),
            "written on leave"
        );
        assert!(scene.guard.blocked(), "the landing shows the draft banner");
        // Resume: the editor is as it was, edits and undo history included.
        scene.resume_draft();
        assert_eq!(scene.mode, Mode::Edit);
        assert!(scene.dirty && scene.editor.can_undo() && !scene.guard.blocked());
        assert_eq!(scene.editor.doc.bpm, 90.0);
    }

    #[test]
    fn back_without_edits_leaves_no_draft_and_discard_drops_the_parked_edits() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        scene.dirty = false;
        scene.leave_editor();
        assert_eq!(scene.mode, Mode::Record);
        assert!(store::read_draft(dir.path()).is_none() && !scene.guard.blocked());

        let mut scene = editing(dir.path());
        scene.apply(Command::SetTempo(90.0));
        scene.leave_editor();
        assert!(store::read_draft(dir.path()).is_some());
        assert_eq!(scene.discard_waiting_draft(), None);
        assert!(
            store::read_draft(dir.path()).is_none(),
            "the draft file is gone"
        );
        assert!(!scene.guard.blocked() && !scene.dirty && scene.editor.doc.notes.is_empty());
    }

    #[test]
    fn a_waiting_draft_after_back_still_blocks_recording() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        scene.apply(Command::SetTempo(90.0));
        scene.leave_editor();
        assert!(!scene.begin_take(Instant::now()), "Resume or Discard first");
    }

    #[test]
    fn escape_in_the_editor_goes_back_unless_an_overlay_or_dialog_took_it() {
        use crate::ui::kit::testing::{frame, keys};
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        let esc = || keys(&[KeyCode::Escape]);
        crate::ui::kit::reset();
        frame(esc(), || scene.editor_escape(true));
        assert!(
            !scene.edit_act.back,
            "a closed menu or dialog took this Escape"
        );
        scene.form = Some(SaveForm::new("", ""));
        frame(esc(), || scene.editor_escape(false));
        assert!(!scene.edit_act.back, "the Save dialog is open");
        scene.form = None;
        frame(esc(), || scene.editor_escape(false));
        assert!(scene.edit_act.back);
        // Not in the landing: the shell's Back handles it there.
        let mut landing = scene_in(dir.path(), None, None);
        frame(esc(), || landing.editor_escape(false));
        assert!(!landing.edit_act.back);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_transcribe_panel_ticks_where_it_may_and_never_over_an_edit() {
        // The page itself, and the landing following a job that carries on after Back.
        assert_eq!(tx_tick(Mode::Transcribe, false, false, false), TxTick::Page);
        assert_eq!(tx_tick(Mode::Record, false, false, true), TxTick::Follow);
        assert_eq!(tx_tick(Mode::Record, false, false, false), TxTick::Balance);
        // A waiting draft or a running take keep the landing from opening a finished job.
        assert_eq!(tx_tick(Mode::Record, false, true, true), TxTick::Balance);
        assert_eq!(tx_tick(Mode::Record, true, false, true), TxTick::Balance);
        // The editor is never replaced under the player's hands; its job waits unread.
        assert_eq!(tx_tick(Mode::Edit, false, false, true), TxTick::Idle);
        assert_eq!(tx_tick(Mode::Transcribe, true, false, true), TxTick::Idle);
    }

    #[test]
    fn back_from_transcribe_returns_to_the_landing_and_a_running_job_keeps_polling() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = scene_in(dir.path(), None, None);
        scene.mode = Mode::Transcribe;
        let job = crate::create::transcribe::JobFile {
            id: "job-1".to_string(),
            upload_id: "up-1".to_string(),
            started_at: 0,
        };
        scene.transcribe.set_state_for_test(
            crate::create::transcribe::TranscribeState::Running(40),
            Some(job),
        );
        scene.leave_transcribe();
        assert_eq!(scene.mode, Mode::Record, "the same scene, the landing");
        assert!(
            scene.transcribe.keeps_running(),
            "the job is still followed"
        );
        assert!(matches!(
            scene.transcribe.state(),
            crate::create::transcribe::TranscribeState::Running(40)
        ));
        assert!(scene.transcribe.cancellable());
        assert_eq!(
            tx_tick(
                scene.mode,
                false,
                scene.guard.blocked(),
                scene.transcribe.keeps_running()
            ),
            TxTick::Follow
        );
    }

    #[test]
    fn escape_on_transcribe_goes_back_unless_an_overlay_or_the_nickname_dialog_took_it() {
        use crate::ui::kit::testing::{frame, keys};
        let dir = tempfile::tempdir().unwrap();
        let esc = || keys(&[KeyCode::Escape]);
        let mut scene = scene_in(dir.path(), None, None);
        scene.mode = Mode::Transcribe;
        crate::ui::kit::reset();
        frame(esc(), || scene.transcribe_escape(true));
        assert!(
            !scene.tx_out.back,
            "a closed menu or dialog took this Escape"
        );
        scene.transcribe.open_dialog_for_test();
        frame(esc(), || scene.transcribe_escape(false));
        assert!(
            !scene.tx_out.back,
            "the nickname dialog is open: it closes first"
        );
        scene.transcribe.nickname_cancelled();
        frame(esc(), || scene.transcribe_escape(false));
        assert!(scene.tx_out.back, "then Escape goes back to the landing");
        // The landing and the editor leave it to the shell and the editor.
        let mut landing = scene_in(dir.path(), None, None);
        frame(esc(), || landing.transcribe_escape(false));
        assert!(!landing.tx_out.back);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_overline_tells_how_fresh_the_draft_is() {
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        let now = Instant::now();
        scene.dirty = true;
        assert_eq!(scene.overline(now), "Create \u{b7} not saved yet");
        scene.write_draft_if_dirty();
        let written = scene.draft_written.expect("written");
        assert_eq!(
            scene.overline(written + Duration::from_secs(8)),
            "Create \u{b7} draft saved 8 s ago"
        );
        // A recording opened from a file and not edited.
        scene.dirty = false;
        scene.draft_written = None;
        scene.current = Some(dir.path().join("a.mid"));
        assert_eq!(scene.overline(now), "Create");
    }

    #[test]
    fn the_toolbar_edits_the_selection_as_before() {
        use course_model::smf::Hand;
        let dir = tempfile::tempdir().unwrap();
        let mut scene = editing(dir.path());
        scene.editor.doc.selection = [0].into();
        scene.apply_edit(editor::EditOutcome {
            set_hand: Some(Hand::Left),
            ..Default::default()
        });
        assert_eq!(scene.editor.doc.notes[0].hand, Hand::Left);
        assert!(scene.dirty && scene.editor.can_undo());
        // The hand it already has is no edit.
        let undo_depth = scene.editor.can_undo();
        scene.apply_edit(editor::EditOutcome {
            set_hand: Some(Hand::Left),
            ..Default::default()
        });
        assert!(scene.editor.undo() && scene.editor.doc.notes[0].hand == Hand::Right);
        assert!(
            undo_depth && !scene.editor.can_undo(),
            "one change, one undo"
        );
        scene.apply_edit(editor::EditOutcome {
            redo: true,
            ..Default::default()
        });
        assert_eq!(scene.editor.doc.notes[0].hand, Hand::Left);
        scene.apply_edit(editor::EditOutcome {
            tempo: Some(300.0),
            snap: Some(false),
            metre: Some(Metre::SixEight),
            ..Default::default()
        });
        assert_eq!(
            (
                scene.editor.doc.bpm,
                scene.editor.doc.metre,
                scene.roll.snap
            ),
            (MAX_BPM, Metre::SixEight, false)
        );
        assert_eq!(scene.roll.grid, Metre::SixEight.default_grid());
        scene.apply_edit(editor::EditOutcome {
            delete: true,
            ..Default::default()
        });
        assert!(scene.editor.doc.notes.is_empty());
        scene.apply_edit(editor::EditOutcome {
            save: true,
            back: true,
            play: true,
            ..Default::default()
        });
        assert!(scene.form.is_some());
        assert_eq!(
            scene.edit_act,
            EditAct {
                back: true,
                play: true
            }
        );
        // New is gone: the page has no way to start over from the editor.
        assert_eq!(scene.prompt, DraftPrompt::None);
    }

    #[test]
    fn the_editor_draws_in_every_theme_at_both_widths_and_follows_the_page() {
        use neothesia_core::design::studio::ThemeKind;
        let dir = tempfile::tempdir().unwrap();
        for window in [1920.0_f32, 1440.0] {
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                let mut scene = editing(dir.path());
                scene.editor.doc.selection = [0].into();
                scene.title = "T".repeat(80);
                let content = editor::tests::content(window);
                let shapes = editor::tests::headless(window, kind, || scene.render_edit(content));
                assert!(
                    shapes.len() > 80,
                    "{window} {kind:?}: {} shapes",
                    shapes.len()
                );
                let lay = editor::editor_layout(content, &editor::status_of(&scene.editor.doc));
                assert_eq!(
                    scene.roll.card(),
                    lay.roll,
                    "the roll sits in its card at {window}"
                );
            }
        }
    }

    /// The opening bars of "Ode to Joy" (public domain): the tune in the right hand, root and
    /// fifth under it in the left, in 4/4 at 100 BPM.
    fn ode_to_joy() -> EditDoc {
        use course_model::smf::{Hand, LessonNote};
        let tune: [(u8, f32); 30] = [
            (64, 1.0),
            (64, 1.0),
            (65, 1.0),
            (67, 1.0),
            (67, 1.0),
            (65, 1.0),
            (64, 1.0),
            (62, 1.0),
            (60, 1.0),
            (60, 1.0),
            (62, 1.0),
            (64, 1.0),
            (64, 1.5),
            (62, 0.5),
            (62, 2.0),
            (64, 1.0),
            (64, 1.0),
            (65, 1.0),
            (67, 1.0),
            (67, 1.0),
            (65, 1.0),
            (64, 1.0),
            (62, 1.0),
            (60, 1.0),
            (60, 1.0),
            (62, 1.0),
            (64, 1.0),
            (62, 1.5),
            (60, 0.5),
            (60, 2.0),
        ];
        let mut notes = Vec::new();
        let mut at = 0.0;
        for (pitch, len) in tune {
            // A short gap before the next note, as played.
            notes.push(LessonNote {
                hand: Hand::Right,
                pitch,
                start_beats: at,
                len_beats: len - 0.1,
                velocity: 70 + (pitch % 5) * 12,
            });
            at += len;
        }
        for bar in 0..8 {
            let (root, fifth) = if bar % 2 == 0 { (48, 55) } else { (43, 50) };
            for (k, pitch) in [root, fifth].into_iter().enumerate() {
                notes.push(LessonNote {
                    hand: Hand::Left,
                    pitch,
                    start_beats: bar as f32 * 4.0 + k as f32 * 2.0,
                    len_beats: 1.9,
                    velocity: 80,
                });
            }
        }
        EditDoc {
            notes,
            bpm: 100.0,
            ..EditDoc::default()
        }
    }

    fn render_editor_png(
        scene: &mut CreateScene,
        kind: neothesia_core::design::studio::ThemeKind,
        window: f32,
    ) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let shell = crate::ui::shell::shell_layout(window);
        let device = crate::ui::shell::DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
        let image = crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(window, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|egui_ui| {
                    let ctx = egui_ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, window, gfx::VIRTUAL_H, bg);
                    crate::ui::shell::set_content_rect(Some(shell.content));
                    crate::ui::shell::sidebar(
                        &shell,
                        crate::ui::shell::SidebarItem::Create,
                        &device,
                        &Default::default(),
                    );
                    scene.render_edit(shell.content);
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::shell::set_content_rect(None);
        crate::ui::kit::reset();
        image
    }

    /// `CREATE_PNG_DIR=design/studio-stage/4 cargo test -p neothesia write_create_editor_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_create_editor_pngs() {
        use neothesia_core::design::studio::ThemeKind;
        let out = std::env::var_os("CREATE_PNG_DIR")
            .map(PathBuf::from)
            .expect("set CREATE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let dir = tempfile::tempdir().unwrap();
        for (kind, name) in [
            (ThemeKind::Dark, "create-editor-dark.png"),
            (ThemeKind::Light, "create-editor-light.png"),
        ] {
            let mut scene = scene_in(dir.path(), None, None);
            scene.load_doc(ode_to_joy());
            scene.dirty = true;
            scene.draft_written = Some(Instant::now() - Duration::from_secs(8));
            // The first notes of bar 3 are picked, with a box drawn round them.
            let doc = &mut scene.editor.doc;
            doc.selection = doc
                .notes
                .iter()
                .enumerate()
                .filter(|(_, n)| {
                    n.hand == course_model::smf::Hand::Right && (8.0..11.0).contains(&n.start_beats)
                })
                .map(|(i, _)| i)
                .collect();
            scene.roll.cursor = 17.0;
            scene.roll.view.px_per_beat = 44.0;
            let lay = editor::editor_layout(
                crate::ui::shell::shell_layout(1920.0).content,
                &editor::status_of(&scene.editor.doc),
            );
            scene.roll.set_rect(lay.roll);
            let v = scene.roll.view;
            scene.roll.show_box(
                (v.beat_to_x(7.8), v.pitch_to_y(63)),
                (v.beat_to_x(10.9), v.pitch_to_y(59)),
            );
            render_editor_png(&mut scene, kind, 1920.0)
                .save(out.join(name))
                .unwrap();
        }
        let mut scene = scene_in(dir.path(), None, None);
        scene.load_doc(ode_to_joy());
        scene.title = "Ode to Joy".into();
        render_editor_png(&mut scene, ThemeKind::Light, 1440.0)
            .save(out.join("create-editor-rail-light.png"))
            .unwrap();
    }

    #[test]
    fn the_banners_discard_asks_first_and_only_the_confirm_discards() {
        use crate::ui::kit::overlay::{dialog_buttons, dialog_rect};
        use crate::ui::kit::testing::{at, frame, press, release};
        let dir = tempfile::tempdir().unwrap();
        store::write_draft(dir.path(), &note_doc());
        let content = editor::tests::content(1920.0);
        let mid = |r: Rect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let inputs = Inputs {
            keyboard: true,
            microphone: true,
        };
        let canvas = Rect::new(0.0, 0.0, 1920.0, crate::gfx::VIRTUAL_H);
        let (confirm, keep) = dialog_buttons(
            dialog_rect(canvas, &view::discard_spec()),
            &view::discard_spec(),
        );

        crate::ui::theme::with_reduce_motion(true, || {
            for choice in ["discard", "keep", "escape"] {
                crate::ui::kit::reset();
                let mut scene = scene_in(dir.path(), store::read_draft(dir.path()), None);
                assert!(scene.guard.blocked());
                let step = |scene: &mut CreateScene, input: FrameInput| {
                    frame(input, || {
                        scene.ui.overlays.handle_escape();
                        let mut out = scene.draw_record(inputs, 0.0, true, Instant::now(), content);
                        scene.ask_discard(&mut out);
                        scene.finish_overlays(out);
                    });
                    scene.answer_discard();
                };
                // Click the banner's Discard.
                let (discard, _) = view::banner_buttons(
                    view::landing_layout(content, true, 0, None).banner.unwrap(),
                );
                let (x, y) = mid(discard);
                step(&mut scene, FrameInput::default());
                step(&mut scene, press(x, y));
                step(&mut scene, release(x, y));
                step(&mut scene, at(0.0, 0.0));
                assert!(
                    scene.ui.overlays.is_open() && scene.prompt == DraftPrompt::ConfirmDiscard,
                    "the confirm is open"
                );
                assert!(
                    scene.guard.blocked() && store::read_draft(dir.path()).is_some(),
                    "nothing is discarded yet"
                );
                assert_eq!(scene.outcome, view::Outcome::default());

                match choice {
                    "discard" => {
                        let (x, y) = mid(confirm);
                        step(&mut scene, press(x, y));
                        step(&mut scene, release(x, y));
                        assert!(!scene.ui.overlays.is_open() && scene.prompt == DraftPrompt::None);
                        assert!(
                            scene.outcome.discard_draft,
                            "the confirmed Discard goes on to discard"
                        );
                        assert_eq!(scene.discard_waiting_draft(), None);
                        assert!(!scene.guard.blocked() && store::read_draft(dir.path()).is_none());
                        store::write_draft(dir.path(), &note_doc());
                    }
                    "keep" => {
                        let (x, y) = mid(keep.unwrap());
                        step(&mut scene, press(x, y));
                        step(&mut scene, release(x, y));
                    }
                    _ => step(
                        &mut scene,
                        crate::ui::kit::testing::keys(&[KeyCode::Escape]),
                    ),
                }
                if choice != "discard" {
                    assert!(
                        !scene.ui.overlays.is_open() && scene.prompt == DraftPrompt::None,
                        "{choice}: the confirm closed"
                    );
                    assert!(
                        scene.guard.blocked() && store::read_draft(dir.path()).is_some(),
                        "{choice}: the draft is kept"
                    );
                    assert_eq!(scene.outcome, view::Outcome::default(), "{choice}");
                }
            }
            crate::ui::kit::reset();
        });
    }

    #[test]
    fn page_sounds_are_registered_with_the_mic_guard() {
        use midi_file::midly::num::u7;
        let conn = crate::output_manager::OutputConnection::DummyOutput;
        let click = MidiMessage::NoteOn {
            key: u7::new(96),
            vel: u7::new(110),
        };
        send_tracked(&conn, record::CLICK_CHANNEL, click);
        let now = crate::mic_filter::now_secs();
        assert!(crate::mic_filter::with_sounding(
            |s| s.is_guarded(96, now, 0.1)
        ));
    }
}
