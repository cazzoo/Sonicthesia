//! The Create page: record a take, fix it in a piano roll, save it as a MIDI file in
//! "My recordings".

mod piano_roll;
mod record;
mod save_form;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use midi_file::midly::MidiMessage;
use neothesia_core::design::colors;

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::create::doc::{Command, EditDoc, Editor, Grid, MAX_BPM, MIN_BPM};
use crate::create::store::{self, SaveError, SaveTarget};
use crate::create::take::Metre;
use crate::gfx::prelude::*;
use crate::scene::courses::ui::{self, rgb};
use crate::scene::ply_fonts;
use crate::scene::ply_scene::PlyScene;
use crate::ui::components::{Header, NavItem};
use crate::virtual_resolution::vmouse;

use self::piano_roll::{PianoRoll, Playback, RollInput, channel_of};
use self::record::{Action, Inputs, RecordSettings, Take};
use self::save_form::{FormAction, SaveForm};

const DRAFT_EVERY: Duration = Duration::from_secs(10);

/// What a confirmed discard goes on to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    New,
    Open(PathBuf),
}

/// The question the page is asking about an unsaved recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftPrompt {
    None,
    /// "Resume unsaved recording / Discard".
    Resume,
    /// "Discard unsaved recording?"
    ConfirmDiscard(After),
}

/// What to ask when the page is entered, `open` being the recording to edit, if any.
pub fn entry_prompt(draft_exists: bool, open: Option<PathBuf>) -> DraftPrompt {
    match (draft_exists, open) {
        (false, _) => DraftPrompt::None,
        (true, None) => DraftPrompt::Resume,
        (true, Some(path)) => DraftPrompt::ConfirmDiscard(After::Open(path)),
    }
}

/// What to ask before New or opening another recording, when `unsaved` work would be lost.
pub fn leave_prompt(unsaved: bool, after: After) -> DraftPrompt {
    if unsaved { DraftPrompt::ConfirmDiscard(after) } else { DraftPrompt::None }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Record,
    Edit,
}

pub struct CreateScene {
    header: Header,
    pending: Option<NeothesiaEvent>,
    mode: Mode,
    settings: RecordSettings,
    take: Option<Take>,
    editor: Editor,
    roll: PianoRoll,
    playback: Option<Playback>,
    form: Option<SaveForm>,
    prompt: DraftPrompt,
    /// The draft found on entering, kept for "Resume".
    found_draft: Option<EditDoc>,
    quantize_menu: bool,
    /// Edits since the last save or open.
    dirty: bool,
    /// The file being edited, when the recording came from one.
    current: Option<PathBuf>,
    title: String,
    artist: String,
    dir: Option<PathBuf>,
    last_draft: Instant,
}

impl CreateScene {
    pub fn new(ctx: &mut Context, open: Option<PathBuf>) -> Self {
        let dir = store::recordings_dir();
        let found_draft = dir.as_deref().and_then(store::read_draft);
        let prompt = entry_prompt(found_draft.is_some(), open.clone());
        let mut scene = Self {
            header: Header::for_page(NavItem::Create),
            pending: None,
            mode: Mode::Record,
            settings: RecordSettings::default(),
            take: None,
            editor: Editor::default(),
            roll: PianoRoll::new(Metre::FourFour.default_grid()),
            playback: None,
            form: None,
            prompt,
            found_draft,
            quantize_menu: false,
            dirty: false,
            current: None,
            title: String::new(),
            artist: String::new(),
            dir,
            last_draft: Instant::now(),
        };
        if let Some(path) = open
            && scene.prompt == DraftPrompt::None
        {
            scene.open_file(ctx, path);
        }
        scene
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
    }

    fn discard_draft(&mut self) {
        self.found_draft = None;
        if let Some(dir) = &self.dir {
            store::clear_draft(dir);
        }
    }

    fn send(ctx: &Context, channel: u8, message: MidiMessage) {
        ctx.output_manager.connection().midi_event_untracked(channel.into(), message);
    }

    fn send_note(ctx: &Context, channel: u8, pitch: u8, vel: u8, on: bool) {
        let key = pitch.into();
        let message = if on {
            MidiMessage::NoteOn { key, vel: vel.into() }
        } else {
            MidiMessage::NoteOff { key, vel: 0.into() }
        };
        Self::send(ctx, channel, message);
    }

    fn inputs(ctx: &Context) -> Inputs {
        Inputs::from_devices(&ctx.midi_input.devices(), &ctx.midi_input.microphone_status())
    }

    fn start_take(&mut self, ctx: &mut Context) {
        self.stop_playback(ctx);
        self.take = Some(Take::begin(&self.settings, Instant::now()));
    }

    /// Stop the running take and open what it recorded.
    fn stop_take(&mut self, ctx: &mut Context) {
        let Some(mut take) = self.take.take() else { return };
        for (ch, note, vel, on) in take.release_clicks() {
            Self::send_note(ctx, ch, note, vel, on);
        }
        let fin = take.finish(Instant::now());
        match fin.notes {
            Ok(notes) => {
                let doc = EditDoc { notes, bpm: fin.bpm, metre: fin.metre, ..EditDoc::default() };
                self.load_doc(doc);
                self.dirty = true;
                self.title.clear();
                self.artist.clear();
            }
            Err(_) => ctx.toast.show("Nothing was recorded"),
        }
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
            self.playback = Some(Playback::new(&self.editor.doc, self.roll.cursor, Instant::now()));
        }
    }

    /// Everything that must stop before the page is left.
    fn before_leave(&mut self, ctx: &mut Context) {
        self.stop_playback(ctx);
        if self.take.is_some() {
            self.stop_take(ctx);
        }
        self.write_draft_if_dirty();
    }

    fn write_draft_if_dirty(&mut self) {
        if self.dirty
            && self.mode == Mode::Edit
            && let Some(dir) = &self.dir
        {
            store::write_draft(dir, &self.editor.doc);
        }
        self.last_draft = Instant::now();
    }

    fn save(&mut self, ctx: &mut Context, target: Option<SaveTarget>) {
        let (Some(dir), Some(form)) = (self.dir.clone(), self.form.as_mut()) else { return };
        let title = form.title.text.trim().to_string();
        let artist = form.artist_text();
        let target = target.unwrap_or_else(|| match &self.current {
            Some(path) => SaveTarget::Replace(path.clone()),
            None => SaveTarget::New,
        });
        match store::save(&dir, &self.editor.doc, &title, artist.as_deref(), target) {
            Ok(path) => {
                self.current = Some(path);
                self.title = title;
                self.artist = artist.unwrap_or_default();
                self.dirty = false;
                self.form = None;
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

    fn ask(&mut self, ctx: &mut Context, after: After) {
        match leave_prompt(self.dirty, after.clone()) {
            DraftPrompt::None => self.run_after(ctx, after),
            prompt => self.prompt = prompt,
        }
    }

    fn run_after(&mut self, ctx: &mut Context, after: After) {
        self.stop_playback(ctx);
        self.discard_draft();
        match after {
            After::New => self.new_recording(),
            After::Open(path) => self.open_file(ctx, path),
        }
    }
}

impl Drop for CreateScene {
    fn drop(&mut self) {
        self.write_draft_if_dirty();
    }
}

impl PlyScene for CreateScene {
    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Create)
    }

    fn handle_midi_event_stamped(&mut self, _channel: u8, message: &MidiMessage, at: Instant, offset_secs: f64) {
        if let Some(take) = &mut self.take {
            take.on_event(message, at, offset_secs);
        }
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let now = Instant::now();
        let modal = self.prompt != DraftPrompt::None;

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
            } else if inputs.blocked().is_some() {
                // The device went away mid-take: keep what was played.
                ctx.toast.show("Input disconnected, the take was kept");
                self.stop_take(ctx);
            }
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

        let typing = self.form.as_ref().is_some_and(SaveForm::typing);
        if self.mode == Mode::Edit && !modal && self.form.is_none() && !typing {
            let command = crate::gfx::command_down();
            if is_key_pressed(KeyCode::Space) {
                self.toggle_playback(ctx);
            }
            if is_key_pressed(KeyCode::Delete) && !self.editor.doc.selection.is_empty() {
                let ids = self.editor.doc.selection.iter().copied().collect();
                self.apply(Command::Delete(ids));
            }
            if command && is_key_pressed(KeyCode::Z) {
                let moved = if crate::gfx::shift_down() { self.editor.redo() } else { self.editor.undo() };
                self.dirty |= moved;
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            if self.form.is_some() {
                self.form = None;
            } else if self.prompt != DraftPrompt::None {
                self.prompt = DraftPrompt::None;
            } else if self.take.is_none() {
                self.before_leave(ctx);
                return Some(NeothesiaEvent::Back);
            }
        }

        if now.duration_since(self.last_draft) >= DRAFT_EVERY {
            self.write_draft_if_dirty();
        }

        let event = self.pending.take();
        if event.is_some() {
            self.before_leave(ctx);
        }
        event
    }

    fn render(&mut self, ctx: &mut Context) {
        clear_background(ui::rgb(colors::BACKGROUND));
        let (mx, my) = vmouse();
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        let modal = self.prompt != DraftPrompt::None || self.form.is_some();
        // Page content ignores clicks while a dialog is open or on the header.
        let click = (mx, my, pressed && my > ui::HEADER_H && !modal);

        ui::title("Create", 80.0, 64.0 + ui::BELOW_HEADER - 12.0);
        match self.mode {
            Mode::Record => self.render_record(ctx, click),
            Mode::Edit => self.render_edit(ctx, click, modal),
        }

        if let Some(form) = &mut self.form {
            match form.draw((mx, my, pressed)) {
                FormAction::None => {}
                FormAction::Cancel => self.form = None,
                FormAction::Save => self.save(ctx, None),
                FormAction::Replace(path) => self.save(ctx, Some(SaveTarget::Replace(path))),
                FormAction::SaveAsNew => {
                    if let (Some(dir), Some(form)) = (self.dir.clone(), &self.form) {
                        let path = store::next_free_name(&dir, &store::slug(&form.title.text));
                        self.save(ctx, Some(SaveTarget::Replace(path)));
                    }
                }
            }
        }
        self.render_prompt(ctx, (mx, my, pressed));

        // Drawn last: it sits over the page.
        if let Some(nav) = self
            .header
            .render(mx, my, pressed)
            .filter(|n| *n != NavItem::Create)
        {
            self.pending = Some(nav.event(None));
        }
    }
}

impl CreateScene {
    fn render_record(&mut self, ctx: &mut Context, click: (f32, f32, bool)) {
        let now = Instant::now();
        let inputs = Self::inputs(ctx);
        let x = 80.0;
        let y = 64.0 + ui::BELOW_HEADER + 60.0;

        if self.take.is_some() {
            let level = (self.settings.input == record::Input::Microphone)
                .then(|| record::mic_meter(ctx.midi_input.microphone_level_db()));
            if let Some(take) = &self.take {
                take.draw(x, y, 1920.0 - 160.0, now, level);
            }
            if record::draw_stop(x, y + 290.0, click) == Action::Stop {
                self.stop_take(ctx);
            }
            return;
        }

        self.settings.input = inputs.pick(self.settings.input);
        if record::draw_controls(&mut self.settings, inputs, x, y, click) == Action::Record {
            self.start_take(ctx);
        }
        ui::body(
            "Play on your keyboard or into the microphone. Fix the take afterwards in the piano roll.",
            x,
            y + 200.0,
            18.0,
        );
        if ui::button("Start with an empty roll", x, y + 240.0, 300.0, 48.0, false, click) {
            let doc = EditDoc { bpm: self.settings.bpm, metre: self.settings.metre, ..EditDoc::default() };
            self.load_doc(doc);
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
            self.ask(ctx, After::New);
        }
        x += 12.0;
        let (can_undo, can_redo) = (self.editor.can_undo(), self.editor.can_redo());
        if btn("Undo", 90.0, false, &mut x, row1) && self.editor.undo() {
            self.dirty = true;
        }
        if !can_undo {
            draw_rectangle(x - 98.0, row1, 90.0, 44.0, Color::new(0.0, 0.0, 0.0, 0.5));
        }
        if btn("Redo", 90.0, false, &mut x, row1) && self.editor.redo() {
            self.dirty = true;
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

    fn render_prompt(&mut self, ctx: &mut Context, input: (f32, f32, bool)) {
        if self.prompt == DraftPrompt::None {
            return;
        }
        let (x, y, w, h) = (560.0, 380.0, 800.0, 230.0);
        draw_rectangle(0.0, 0.0, 1920.0, 1080.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle(x, y, w, h, rgb(colors::SURFACE_CONTAINER_HIGH));
        let resume = self.prompt == DraftPrompt::Resume;
        let question = if resume { "Resume unsaved recording?" } else { "Discard unsaved recording?" };
        ply_fonts::draw_headline(question, x + 30.0, y + 70.0, 30.0, rgb(colors::ON_SURFACE));
        let (yes, no) = if resume { ("Resume", "Discard") } else { ("Discard", "Keep editing") };
        let primary = ui::button(yes, x + 30.0, y + 140.0, 220.0, 56.0, true, input);
        let secondary = ui::button(no, x + 270.0, y + 140.0, 240.0, 56.0, false, input);
        let prompt = std::mem::replace(&mut self.prompt, DraftPrompt::None);
        match (prompt.clone(), primary, secondary) {
            (DraftPrompt::Resume, true, _) => {
                if let Some(doc) = self.found_draft.take() {
                    self.load_doc(doc);
                    self.dirty = true;
                }
            }
            (DraftPrompt::Resume, _, true) => self.discard_draft(),
            (DraftPrompt::ConfirmDiscard(after), true, _) => self.run_after(ctx, after),
            (DraftPrompt::ConfirmDiscard(_), _, true) => {}
            (p, false, false) => self.prompt = p,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_prompt_states() {
        let path = PathBuf::from("a.mid");
        assert_eq!(entry_prompt(false, None), DraftPrompt::None);
        assert_eq!(entry_prompt(false, Some(path.clone())), DraftPrompt::None);
        assert_eq!(entry_prompt(true, None), DraftPrompt::Resume);
        assert_eq!(
            entry_prompt(true, Some(path.clone())),
            DraftPrompt::ConfirmDiscard(After::Open(path.clone()))
        );
        assert_eq!(leave_prompt(false, After::New), DraftPrompt::None);
        assert_eq!(leave_prompt(true, After::New), DraftPrompt::ConfirmDiscard(After::New));
        assert_eq!(
            leave_prompt(true, After::Open(path.clone())),
            DraftPrompt::ConfirmDiscard(After::Open(path))
        );
    }
}
