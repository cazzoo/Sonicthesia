//! "Make something for a child": a grown-up makes a game or a course by playing notes, tries
//! it as the child will see it, and gives it to a child of this computer. The draft is saved by
//! itself.

mod data;
#[cfg(test)]
mod snapshots;
mod view;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use kids_pack::Pack;
use midi_file::midly::{MidiMessage, num::u7};
use neothesia_core::design::studio::motion;

use self::data::{Draft, FULL, NO_TITLE, SAVE_AFTER_SECS, Unfinished, problem_text};
use self::view::{Act, EditorLayout, EditorProps};
use crate::NeothesiaEvent;
use crate::context::Context;
use crate::gfx::{prelude::*, window_focus_lost};
use crate::kids_packs::{self, Child};
use crate::output_manager::OutputConnection;
use crate::scene::community::kids_share::{KidsShareEnd, KidsShareForm};
use crate::scene::kids::logic::{BLACKS, CHARACTERS, Game, Key, Screen};
use crate::scene::kids::{Out, Preview, note_of, play_sounds};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::child_chooser::ChildChooser;
use crate::ui::kit::focus;
use crate::ui::kit::icon::Icon;
use crate::ui::kit::overlay::{DialogSpec, OverlayResult, Overlays};
use crate::ui::kit::text_input::TextInput;
use crate::ui::kit::{WidgetId, tween};
use crate::ui::shell::{SidebarItem, content_rect};
use crate::ui::theme::reduce_motion;
use crate::virtual_resolution::{vmouse, vw};

/// The time between two notes of "Listen".
const LISTEN_SECS: f64 = 0.42;
const TITLE_MAX: usize = 80;
const BLACK_KEY: &str = "A black key adds nothing. Only the white keys count.";
const FULL_COURSE: &str = "A course holds 8 stones at most.";
const NOT_SAVED: &str = "Could not save. Check that the profile folder can be written to.";

/// What is to be told or done with the app, which only `update` has.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Effect {
    Done(String),
    Failed(String),
    Back,
    /// Open the share form on this draft.
    Share(String),
}

/// What the confirm on screen asks about.
enum Asking {
    Delete(String),
    Leave,
}

/// "Listen": the notes of the stone, one after the other.
struct Listening {
    notes: Vec<u8>,
    next: usize,
    /// When the next note starts.
    at: f64,
    sounding: Option<u8>,
}

/// What the editor has to say under the notes.
#[derive(Default)]
struct Hints {
    /// The black key was mentioned: once is enough for a draft.
    black_said: bool,
    black_now: bool,
    /// A note was refused because the stone is full.
    full: bool,
    /// Try, Give or Share found this stone empty.
    refused: bool,
}

/// "Give to a child", while open.
struct Giving {
    pack: Pack,
    chooser: ChildChooser,
    children: Vec<Child>,
}

pub struct KidsEditorScene {
    /// The grown-up's data folder, where the drafts are.
    dir: Option<PathBuf>,
    /// Where the profiles are, to find the children.
    root: Option<PathBuf>,
    /// The drafts the start page lists.
    drafts: Vec<Pack>,
    /// The ids of those that were shared.
    shared: HashSet<String>,
    /// The share form, while open.
    sharing: Option<KidsShareForm>,
    /// The draft being edited; `None` shows the start page.
    draft: Option<Draft>,
    title: TextInput,
    /// Which keys are down and which characters jump: kids mode's free play.
    piano: Game,
    /// The note the mouse holds down.
    mouse: Option<u8>,
    listen: Option<Listening>,
    preview: Option<Preview>,
    picking: bool,
    giving: Option<Giving>,
    overlays: Overlays,
    asking: Option<Asking>,
    /// The nickname of this computer's account, which the maker's community copies carry.
    maker: Option<String>,
    hints: Hints,
    /// When the draft last changed and is not saved yet.
    changed: Option<f64>,
    /// A failed save was told; not again until one works.
    save_failed: bool,
    /// Back was refused because of it: the next one offers to leave anyway.
    back_refused: bool,
    acts: Vec<Act>,
    out: Vec<Out>,
    effects: Vec<Effect>,
    /// The output, kept so the page can silence what it sounds when it is dropped.
    conn: Option<OutputConnection>,
}

impl KidsEditorScene {
    /// `open` is the id of a draft; `None`, or a draft that cannot be read, is the start page.
    pub fn new(open: Option<String>) -> Self {
        Self::with_dirs(
            neothesia_core::utils::resources::user_config_dir(),
            // Not the player's folder: the list of players is the installation's.
            neothesia_core::utils::resources::installation_data_dir(),
            open,
        )
    }

    fn with_dirs(dir: Option<PathBuf>, root: Option<PathBuf>, open: Option<String>) -> Self {
        let mut piano = Game::new(0.0, 0);
        piano.go(Screen::Free, 0.0);
        let mut scene = Self {
            dir,
            root,
            drafts: Vec::new(),
            shared: HashSet::new(),
            sharing: None,
            draft: None,
            title: TextInput::new(TITLE_MAX, "Title, for grown-ups")
                .allowing(kids_pack::title_char),
            piano,
            mouse: None,
            listen: None,
            preview: None,
            picking: false,
            giving: None,
            overlays: Overlays::default(),
            asking: None,
            maker: None,
            hints: Hints::default(),
            changed: None,
            save_failed: false,
            back_refused: false,
            acts: Vec::new(),
            out: Vec::new(),
            effects: Vec::new(),
            conn: None,
        };
        match open {
            Some(id) => scene.open_draft(&id),
            None => scene.list_drafts(),
        }
        scene
    }

    fn list_drafts(&mut self) {
        self.drafts = self
            .dir
            .as_deref()
            .map(kids_packs::list_drafts)
            .unwrap_or_default();
        let dir = self.dir.as_deref();
        self.shared = self
            .drafts
            .iter()
            .filter(|p| dir.is_some_and(|d| kids_packs::shared_as(d, &p.id).is_some()))
            .map(|p| p.id.clone())
            .collect();
    }

    /// An unreadable draft is left as it is, and the start page shows instead.
    fn open_draft(&mut self, id: &str) {
        let pack = self
            .dir
            .as_deref()
            .and_then(|dir| kids_packs::load_draft(dir, id).ok());
        match pack {
            Some(pack) => self.edit(Draft::open(pack)),
            None => self.list_drafts(),
        }
    }

    fn edit(&mut self, draft: Draft) {
        self.title.text = draft.pack().title.clone();
        self.draft = Some(draft);
        self.hints = Hints::default();
        self.changed = None;
        self.back_refused = false;
    }

    /// Write the draft now, if it changed.
    fn save(&mut self) {
        self.changed = None;
        let (Some(dir), Some(draft)) = (&self.dir, &mut self.draft) else {
            return;
        };
        match draft.save(dir) {
            Ok(()) => {
                self.save_failed = false;
                self.back_refused = false;
            }
            Err(e) => {
                log::warn!("Could not save the draft: {e}");
                if !std::mem::replace(&mut self.save_failed, true) {
                    self.effects.push(Effect::Failed(NOT_SAVED.into()));
                }
            }
        }
    }

    /// Change the draft, and remember that it changed.
    fn change(&mut self, now: f64, change: impl FnOnce(&mut Draft)) {
        if let Some(draft) = &mut self.draft {
            change(draft);
            self.changed = Some(now);
        }
    }

    /// Another stone, or another page: what was said about this one goes.
    fn forget_hints(&mut self) {
        self.hints.black_now = false;
        self.hints.full = false;
        self.hints.refused = false;
    }

    /// Say what became of a note that was to be written.
    fn wrote(&mut self, written: bool, now: f64) {
        match written {
            true => self.changed = Some(now),
            false => self.hints.full = true,
        }
    }

    /// Write the white key `key` into the stone. A black key only says why it does not count.
    fn write(&mut self, key: Key, now: f64) {
        match key {
            Key::Black(_) => {
                if !std::mem::replace(&mut self.hints.black_said, true) {
                    self.hints.black_now = true;
                }
            }
            Key::White(white) => {
                self.forget_hints();
                let mut written = false;
                if let Some(draft) = &mut self.draft {
                    written = draft.add_note(white as u8);
                }
                self.wrote(written, now);
            }
        }
    }

    /// Whether something is over the editor, which then takes no note.
    fn covered(&self) -> bool {
        self.picking || self.giving.is_some() || self.sharing.is_some() || self.overlays.is_open()
    }

    /// A note of a real or computer keyboard. The app already sounds it.
    fn note(&mut self, note: u8, now: f64) {
        if let Some(preview) = &mut self.preview {
            preview.midi(note, now);
        } else if self.draft.is_some() && !self.covered() {
            // Which keys are black does not depend on the octave.
            let key = self.piano.key_for(note);
            if let Key::Black(_) = key {
                self.piano.press(key, now);
                return self.write(key, now);
            }
            self.forget_hints();
            let written = self.draft.as_mut().and_then(|d| d.play_note(note));
            self.piano
                .press(written.map_or(key, |w| Key::White(w.into())), now);
            self.wrote(written.is_some(), now);
        }
    }

    fn release_mouse(&mut self) {
        if let Some(note) = self.mouse.take() {
            self.out.push(Out::Off(note));
        }
    }

    fn stop_listening(&mut self) {
        if let Some(note) = self.listen.take().and_then(|l| l.sounding) {
            self.out.push(Out::Off(note));
        }
    }

    fn end_preview(&mut self) {
        if let Some(mut preview) = self.preview.take() {
            self.out.extend(preview.leave());
        }
    }

    /// No note stays.
    fn release_all(&mut self) {
        self.release_mouse();
        self.stop_listening();
        self.end_preview();
    }

    /// Show what stops the draft from being given or shared.
    fn refuse(&mut self, why: Unfinished) {
        match why {
            Unfinished::Title => {
                self.effects.push(Effect::Failed(NO_TITLE.into()));
            }
            Unfinished::Stone(stone, _) => {
                self.forget_hints();
                self.change_selection(stone);
                self.hints.refused = true;
            }
        }
    }

    fn change_selection(&mut self, stone: usize) {
        if let Some(draft) = &mut self.draft {
            draft.select(stone);
        }
    }

    fn open_give(&mut self) {
        let Some(finished) = self.draft.as_ref().map(Draft::finished) else {
            return;
        };
        let pack = match finished {
            Ok(pack) => pack,
            Err(why) => return self.refuse(why),
        };
        self.release_all();
        self.save();
        let (children, have) = match &self.root {
            Some(root) => (
                kids_packs::children(root),
                kids_packs::who_has(root, &pack.id, self.maker.as_deref()),
            ),
            None => Default::default(),
        };
        let chooser = ChildChooser::from_parts(
            children.iter().map(|c| (c.id.as_str(), c.name.as_str())),
            &have,
        );
        self.giving = Some(Giving {
            pack,
            chooser,
            children,
        });
    }

    /// Give the pack to the picked children; one who has it gets the new one and keeps marks.
    fn give_now(&mut self) {
        let Some(giving) = self.giving.take() else {
            return;
        };
        let picked = giving.chooser.picked();
        let mut given = Vec::new();
        for child in giving.children.iter().filter(|c| picked.contains(&c.id)) {
            match kids_packs::give_own(&child.data_dir, &giving.pack, self.maker.as_deref()) {
                Ok(_) => given.push(child.name.as_str()),
                Err(e) => {
                    log::warn!("Could not give the pack: {e}");
                    let text = format!("Could not give it to {}", child.name);
                    self.effects.push(Effect::Failed(text));
                }
            }
        }
        if !given.is_empty() {
            let text = format!("Given to {}", given.join(", "));
            self.effects.push(Effect::Done(text));
        }
    }

    /// Save the draft and ask for the share form, which needs the app.
    fn open_share(&mut self) {
        match self.draft.as_ref().map(Draft::finished) {
            Some(Ok(pack)) => {
                self.release_all();
                self.save();
                // The form reads the file: not one that is behind the page.
                if !self.save_failed {
                    focus::blur();
                    self.effects.push(Effect::Share(pack.id));
                }
            }
            Some(Err(why)) => self.refuse(why),
            None => {}
        }
    }

    /// The share form ended: it wrote the title and the age, so the draft is read again.
    fn share_ended(&mut self, end: KidsShareEnd) -> Option<NeothesiaEvent> {
        self.sharing = None;
        if let Some((id, at)) = self.draft.as_ref().map(|d| (d.id().to_string(), d.at())) {
            self.open_draft(&id);
            self.change_selection(at);
        }
        match end {
            KidsShareEnd::Closed => None,
            KidsShareEnd::SeeInCommunity => {
                self.leave();
                Some(NeothesiaEvent::ShowKidsCommunity)
            }
        }
    }

    fn try_it(&mut self, now: f64) {
        let Some(stone) = self.draft.as_ref().map(|d| d.stone().clone()) else {
            return;
        };
        match Preview::new(&stone, now) {
            Some(preview) => {
                self.release_all();
                self.save();
                self.forget_hints();
                focus::blur();
                self.preview = Some(preview);
            }
            None => self.hints.refused = true,
        }
    }

    /// Back: from the editor to the start page, from there out of the page.
    fn back(&mut self) {
        if self.draft.is_none() {
            self.effects.push(Effect::Back);
            return;
        }
        self.release_all();
        let told = self.save_failed;
        self.save();
        if !self.save_failed {
            return self.close_editor();
        }
        if std::mem::replace(&mut self.back_refused, true) {
            self.overlays.open_confirm(DialogSpec {
                title: "Leave without saving?".into(),
                body: "What changed since the last save will be lost.".into(),
                primary: "Leave without saving".into(),
                secondary: None,
                danger: true,
                icon: None,
            });
            self.asking = Some(Asking::Leave);
        } else if told {
            // A first failure was just told by `save`.
            self.effects.push(Effect::Failed(NOT_SAVED.into()));
        }
    }

    /// Back to the start page.
    fn close_editor(&mut self) {
        self.draft = None;
        self.changed = None;
        self.picking = false;
        self.giving = None;
        self.list_drafts();
    }

    fn ask_delete(&mut self, id: String) {
        let Some(pack) = self.drafts.iter().find(|p| p.id == id) else {
            return;
        };
        self.overlays.open_confirm(DialogSpec {
            title: format!("Delete \u{201c}{}\u{201d}?", data::shown_title(pack)),
            body: "Children who already have it keep their copy.".into(),
            primary: "Delete".into(),
            secondary: None,
            danger: true,
            icon: Some(Icon::Trash),
        });
        self.asking = Some(Asking::Delete(id));
    }

    fn answer(&mut self, result: OverlayResult) {
        let asked = self.asking.take();
        if result != OverlayResult::DialogPrimary {
            return;
        }
        let id = match asked {
            Some(Asking::Delete(id)) => id,
            Some(Asking::Leave) => return self.close_editor(),
            None => return,
        };
        if let Some(dir) = &self.dir
            && let Err(e) = kids_packs::delete_draft(dir, &id)
        {
            log::warn!("Could not delete the draft: {e}");
            self.effects
                .push(Effect::Failed("Could not delete it".into()));
        }
        self.list_drafts();
    }

    fn apply(&mut self, act: Act, now: f64) {
        match act {
            Act::Back => self.back(),
            Act::New(kind) => self.edit(Draft::new(kind)),
            Act::Open(id) => self.open_draft(&id),
            Act::AskDelete(id) => self.ask_delete(id),
            Act::OpenPicker => self.picking = true,
            Act::ClosePicker => self.picking = false,
            Act::Picture(picture) => {
                self.picking = false;
                self.change(now, |d| d.set_picture(picture));
            }
            Act::TitleDone => focus::blur(),
            Act::Select(stone) => {
                self.stop_listening();
                self.forget_hints();
                self.change_selection(stone);
            }
            Act::AddStone => {
                self.stop_listening();
                self.forget_hints();
                self.change(now, Draft::add_stone);
            }
            Act::RemoveStone => {
                self.stop_listening();
                self.forget_hints();
                self.change(now, Draft::remove_stone);
            }
            Act::MoveStone(forward) => self.change(now, |d| d.move_stone(forward)),
            Act::Activity(activity) => {
                self.forget_hints();
                self.change(now, |d| d.set_activity(activity));
            }
            Act::Listen => {
                self.stop_listening();
                self.listen = self.draft.as_ref().map(|d| Listening {
                    notes: d.stone().notes.clone(),
                    next: 0,
                    at: now,
                    sounding: None,
                });
            }
            Act::Undo => {
                self.stop_listening();
                self.forget_hints();
                self.change(now, Draft::undo);
            }
            Act::Press(key) => {
                // The field gives the computer keyboard back to the piano.
                focus::blur();
                self.stop_listening();
                self.release_mouse();
                self.piano.press(key, now);
                self.mouse = Some(note_of(key));
                self.out.push(Out::On(note_of(key)));
                self.write(key, now);
            }
            Act::Give => self.open_give(),
            // The chooser keeps its own choice.
            Act::ToggleChild => {}
            Act::GiveNow => self.give_now(),
            Act::CloseGive => self.giving = None,
            Act::Share => self.open_share(),
            Act::Try => self.try_it(now),
            Act::EndPreview => self.end_preview(),
            Act::Answered(result) => self.answer(result),
        }
    }

    /// One frame of everything that has a time: "Listen", the try-out and the saving.
    fn tick(&mut self, now: f64) {
        if let Some(listen) = &mut self.listen
            && now >= listen.at
        {
            if let Some(note) = listen.sounding.take() {
                self.out.push(Out::Off(note));
            }
            match listen.notes.get(listen.next) {
                Some(&white) => {
                    let key = Key::White(usize::from(white));
                    listen.next += 1;
                    listen.at = now + LISTEN_SECS;
                    listen.sounding = Some(note_of(key));
                    self.out.push(Out::On(note_of(key)));
                    self.piano.press(key, now);
                }
                None => self.listen = None,
            }
        }
        if let Some(preview) = &mut self.preview {
            self.out.extend(preview.frame(now));
            if preview.finished() {
                self.end_preview();
            }
        }
        if self.changed.is_some_and(|at| now - at >= SAVE_AFTER_SECS) {
            self.save();
        }
    }

    /// The sentence under the notes, and whether it says something is wrong.
    fn hint(&self) -> Option<(&'static str, bool)> {
        let draft = self.draft.as_ref()?;
        if self.hints.full {
            return Some((FULL, true));
        }
        if self.hints.black_now {
            return Some((BLACK_KEY, false));
        }
        let problem = draft.stone().problem();
        match problem {
            // The empty stone already says what to do, until it stops something.
            Some(kids_pack::Problem::Empty) if !self.hints.refused => {}
            Some(problem) => return Some((problem_text(problem), true)),
            None => {}
        }
        if draft.stone().notes.len() >= kids_pack::MAX_NOTES {
            return Some((FULL, false));
        }
        (draft.is_course() && draft.pack().stones.len() >= kids_pack::MAX_STONES)
            .then_some((FULL_COURSE, false))
    }

    /// The white keys that show as pressed, and the black one.
    fn lit(&self, now: f64) -> ([bool; CHARACTERS], Option<usize>) {
        let white = std::array::from_fn(|i| self.piano.lit(Key::White(i), now));
        let black = (0..BLACKS.len()).find(|&b| self.piano.lit(Key::Black(b), now));
        (white, black)
    }

    /// Draw the page inside `content` and gather what was asked for.
    fn draw(&mut self, content: crate::ui::layout::Rect, now: f64) {
        // A confirm takes Escape before anything.
        self.overlays.handle_escape();
        if let Some(preview) = &self.preview {
            preview.draw(now);
            view::edit_button(Preview::corner(), &mut self.acts);
            if focus::consume(KeyCode::Escape) {
                self.acts.push(Act::EndPreview);
            }
            return;
        }
        match &self.draft {
            None => view::start(content, &self.drafts, &self.shared, &mut self.acts),
            Some(draft) => {
                let lay = EditorLayout::new(content, draft.is_course());
                let (lit, black_lit) = self.lit(now);
                let still = reduce_motion();
                let lift = std::array::from_fn(|i| {
                    let up = !still && self.piano.jumping(i, now);
                    tween(
                        WidgetId::new("kids-editor-jump").with(i),
                        if up { view::JUMP } else { 0.0 },
                        motion::HOVER_MS,
                    )
                });
                let props = EditorProps {
                    pack: draft.pack(),
                    at: draft.at(),
                    hint: self.hint(),
                    lit,
                    black_lit,
                    lift,
                };
                view::editor(&lay, &props, &mut self.title, &mut self.acts);
                if self.picking {
                    view::picker(&lay, draft.pack().picture, &mut self.acts);
                }
            }
        }
        if let Some(giving) = &mut self.giving {
            view::give(&mut giving.chooser, &mut self.acts);
        }
        if let Some(result) = self.overlays.draw() {
            // Answering touches files: not while drawing.
            self.acts.push(Act::Answered(result));
        }
        self.escape();
    }

    /// Escape, after what is over the page had its turn: the picker, then the title field,
    /// then the editor. On the start page it is left to the app, which goes back.
    fn escape(&mut self) {
        if self.picking {
            if focus::consume(KeyCode::Escape) {
                self.acts.push(Act::ClosePicker);
            }
        } else if self.giving.is_none()
            && self.sharing.is_none()
            && !self.overlays.is_open()
            && self.draft.is_some()
            && focus::consume_unclaimed(KeyCode::Escape)
        {
            match focus::is_focused(view::title_id()) {
                true => focus::blur(),
                false => self.acts.push(Act::Back),
            }
        }
    }

    /// A press of the mouse on the piano or on the try-out, and the picker's outside.
    fn read_mouse(&mut self, content: crate::ui::layout::Rect, now: f64) {
        let (x, y) = vmouse();
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        if !is_mouse_button_down(MouseButton::Left) || window_focus_lost() {
            self.release_mouse();
            if let Some(preview) = &mut self.preview {
                preview.release();
            }
        }
        if !pressed {
            return;
        }
        if let Some(preview) = &mut self.preview {
            if !view::edit_rect(Preview::corner()).contains(x, y) {
                preview.click(x, y, now);
            }
        } else if let Some(draft) = &self.draft {
            let lay = EditorLayout::new(content, draft.is_course());
            if self.picking {
                if !view::picker_rect(&lay).contains(x, y) {
                    self.acts.push(Act::ClosePicker);
                }
            } else if !self.covered()
                && let Some(key) = lay.key_at(x, y)
            {
                self.acts.push(Act::Press(key));
            }
        }
    }

    /// The title field's text goes into the draft.
    fn take_title(&mut self, now: f64) {
        if let Some(draft) = &mut self.draft
            && draft.pack().title != self.title.text
        {
            draft.set_title(&self.title.text);
            self.changed = Some(now);
        }
    }

    /// Everything that stops and is saved when the page goes away.
    fn leave(&mut self) {
        self.release_all();
        self.take_title(0.0);
        self.save();
    }
}

impl Drop for KidsEditorScene {
    fn drop(&mut self) {
        // The sidebar, Back and a change of player only drop the scene.
        self.leave();
        if let Some(conn) = &self.conn {
            for out in self.out.drain(..) {
                if let Out::Off(note) = out {
                    let off = MidiMessage::NoteOff {
                        key: u7::new(note),
                        vel: u7::new(0),
                    };
                    conn.midi_event(0.into(), off);
                }
            }
        }
    }
}

impl PlyScene for KidsEditorScene {
    fn route(&self) -> Option<crate::nav::Route> {
        let id = self.draft.as_ref().map(|d| d.id().to_string());
        Some(crate::nav::Route::KidsEditor(id))
    }

    fn layout(&self) -> SceneLayout {
        match self.preview {
            Some(_) => SceneLayout::Stage,
            None => SceneLayout::Shell(SidebarItem::Create),
        }
    }

    fn handle_midi_event(&mut self, _channel: u8, message: &MidiMessage) {
        if let MidiMessage::NoteOn { key, vel } = message
            && vel.as_int() > 0
        {
            self.note(key.as_int(), get_time());
        }
    }

    fn on_window_close(&mut self, ctx: &mut Context) {
        self.leave();
        play_sounds(ctx, std::mem::take(&mut self.out));
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        self.conn = Some(ctx.output_manager.connection().clone());
        // The share form first: it takes its own account answers.
        if let Some(end) = self.sharing.as_mut().and_then(|form| form.update(ctx))
            && let Some(event) = self.share_ended(end)
        {
            play_sounds(ctx, std::mem::take(&mut self.out));
            return Some(event);
        }
        let account = ctx.community.account.as_ref();
        self.maker = account.map(|a| a.nickname.clone());
        let now = get_time();
        self.take_title(now);
        for act in std::mem::take(&mut self.acts) {
            self.apply(act, now);
        }
        self.tick(now);
        play_sounds(ctx, std::mem::take(&mut self.out));
        let mut event = None;
        for effect in std::mem::take(&mut self.effects) {
            match effect {
                Effect::Done(text) => ctx.toast.success(text),
                Effect::Failed(text) => ctx.toast.warning(text),
                Effect::Back => event = Some(NeothesiaEvent::Back),
                Effect::Share(id) => self.sharing = Some(KidsShareForm::new(ctx, &id)),
            }
        }
        event
    }

    fn render(&mut self, ctx: &mut Context) {
        let now = get_time();
        let content = match self.preview {
            Some(_) => crate::ui::layout::Rect::new(0.0, 0.0, vw(), 1080.0),
            None => content_rect(),
        };
        self.read_mouse(content, now);
        self.draw(content, now);
        // Over everything else.
        if let Some(form) = &mut self.sharing {
            form.render(ctx);
        }
    }
}

#[cfg(test)]
mod tests;
