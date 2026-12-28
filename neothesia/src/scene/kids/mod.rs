//! Kids mode: a text-free world for a child, from age 3. Four doors (free play, wake the
//! notes, first song, the learning path), and a fifth for the games and courses a grown-up
//! added, where every note is a character. No score, no error and no progression event.

pub(crate) mod art;
pub mod learn;
pub mod logic;
// Used by the editor, which comes in a later change.
#[allow(dead_code)]
mod preview;
#[cfg(test)]
mod snapshots;
pub(crate) mod view;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use kids_pack::{Activity, PackKind};
use midi_file::midly::{MidiMessage, num::u7};

use crate::gfx::{
    KeyCode, MouseButton, get_time, is_key_down, is_mouse_button_down, is_mouse_button_pressed,
    window_focus_lost,
};
use crate::kids_packs::{self, Added};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::kit::display::nickname_palette_index;
use crate::ui::kit::{WidgetId, tween};
use crate::ui::theme::reduce_motion;
use crate::virtual_resolution::{vmouse, vw};
use crate::{NeothesiaEvent, context::Context};
use logic::{BASE_NOTE, BLACKS, CHARACTERS, Game, Hold, Key, PlayPack, SEMITONES, Screen};
use view::{Layout, PanelAction, PanelPacks, PanelRow, Scenery};

// The drawings the Create and Community screens share with kids mode.
pub use art::{CREAM, NIGHT_BLUE, TALLEST_WITH_CREST};
#[allow(unused_imports)]
pub use art::{draw_picture, pack_stone_icon, pack_tile, picture_colors, stone_color, stone_icon};
#[allow(unused_imports)]
pub use preview::Preview;

/// The character that stands for a child in a list of players, picked by their name: its
/// feet at `feet_y`, on `bg`.
pub fn portrait(name: &str, x: f32, feet_y: f32, scale: f32, bg: crate::gfx::Color) {
    let i = nickname_palette_index(name) % CHARACTERS;
    art::character(&art::Character {
        scale,
        ..art::Character::standing(i, x, feet_y, bg)
    });
}

const MOUSE_VELOCITY: u8 = 90;
/// How long each note of a dance sounds.
const DANCE_NOTE_SECS: f64 = 0.24;
const JUMP_MS: u32 = 160;

/// What the game asks of the sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    On(u8),
    Off(u8),
    /// Silence everything, or give the player's volume back.
    Mute(bool),
}

/// What a click lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Lock,
    Home,
    Door(usize),
    Stone(usize),
    /// The ear of a lesson: hear it again.
    Replay,
    Key(Key),
    /// A pack on the shelf.
    Tile(usize),
    /// An arrow of the shelf: forward or back.
    Page(bool),
}

/// The screen's clickable things, as `screen` shows them.
fn target_at(l: &Layout, screen: Screen, x: f32, y: f32) -> Option<Target> {
    let round =
        |r: crate::ui::layout::Rect| (x - r.x - r.w / 2.0).hypot(y - r.y - r.h / 2.0) <= r.w / 2.0;
    if round(l.lock) {
        return Some(Target::Lock);
    }
    if !matches!(screen, Screen::Home | Screen::Asleep) && round(l.home) {
        return Some(Target::Home);
    }
    let door = |doors: &[crate::ui::layout::Rect]| {
        doors
            .iter()
            .position(|r| r.contains(x, y))
            .map(Target::Door)
    };
    match screen {
        Screen::Home => door(&l.home_doors),
        Screen::Shelf => door(&l.doors),
        Screen::Path => l.stones.iter().position(|&r| round(r)).map(Target::Stone),
        Screen::Lesson(stone) if round(l.replay_button(stone == learn::EAR)) => {
            Some(Target::Replay)
        }
        Screen::Free | Screen::Wake | Screen::Song(_) | Screen::Lesson(_) => {
            l.key_at(x, y).map(Target::Key)
        }
        // The screens of the packs depend on what they hold: see `hit`.
        Screen::Asleep | Screen::Packs | Screen::PackPath(_) | Screen::PackStone { .. } => None,
    }
}

/// [`target_at`], with what the packs of `game` put on the screen.
fn hit(l: &Layout, game: &Game, x: f32, y: f32) -> Option<Target> {
    let screen = game.screen();
    let with_packs = match screen {
        Screen::Home => !game.packs().is_empty(),
        Screen::Packs | Screen::PackPath(_) | Screen::PackStone { .. } => true,
        _ => false,
    };
    if !with_packs {
        return target_at(l, screen, x, y);
    }
    // The corner buttons are where they always are.
    let corner = target_at(l, screen, x, y);
    if matches!(corner, Some(Target::Lock | Target::Home)) {
        return corner;
    }
    let round =
        |r: crate::ui::layout::Rect| (x - r.x - r.w / 2.0).hypot(y - r.y - r.h / 2.0) <= r.w / 2.0;
    match screen {
        Screen::Home => l
            .five_doors
            .iter()
            .position(|r| r.contains(x, y))
            .map(Target::Door),
        Screen::Packs => {
            if game.page() > 0 && round(l.previous) {
                return Some(Target::Page(false));
            }
            if game.page() + 1 < game.pages() && round(l.next) {
                return Some(Target::Page(true));
            }
            let first = game.page() * logic::PACKS_PER_PAGE;
            l.tiles
                .iter()
                .position(|r| r.contains(x, y))
                .map(|i| first + i)
                .filter(|&i| i < game.packs().len())
                .map(Target::Tile)
        }
        Screen::PackPath(pack) => {
            let stones = game.packs().get(pack)?.stones.len();
            l.pack_stones(stones)
                .into_iter()
                .position(round)
                .map(Target::Stone)
        }
        _ => {
            let replay = match game.lesson()?.activity() {
                Activity::Ear => Some(true),
                Activity::Learn => Some(false),
                Activity::Light | Activity::Wake => None,
            };
            if replay.is_some_and(|ear| round(l.replay_button(ear))) {
                return Some(Target::Replay);
            }
            l.key_at(x, y).map(Target::Key)
        }
    }
}

/// The note the white key at `i` (0 is C, 7 the C above) sounds in kids mode.
pub fn white_note(i: u8) -> u8 {
    note_of(Key::White(usize::from(i.min(7))))
}

pub(crate) fn note_of(key: Key) -> u8 {
    BASE_NOTE
        + match key {
            Key::White(i) => SEMITONES[i],
            Key::Black(b) => BLACKS[b].1,
        }
}

/// The game with its panel and the notes it holds. No drawing and no `Context`.
struct Core {
    game: Game,
    hold: Hold,
    panel: bool,
    /// The note the mouse holds down.
    mouse: Option<u8>,
    /// Dance notes and when each ends.
    dance: Vec<(u8, f64)>,
    muted: bool,
    out: Vec<Out>,
}

impl Core {
    fn new(now: f64, minutes: u32) -> Self {
        Self {
            game: Game::new(now, minutes),
            hold: Hold::default(),
            panel: false,
            mouse: None,
            dance: Vec::new(),
            muted: false,
            out: Vec::new(),
        }
    }

    /// A key of a real or computer keyboard; the app already sounds it.
    fn midi(&mut self, note: u8, now: f64) {
        if !self.panel {
            self.game.press_note(note, now);
        }
    }

    fn click(&mut self, target: Target, now: f64) {
        if self.panel {
            return;
        }
        match target {
            // Held, not clicked: see `frame`.
            Target::Lock => {}
            Target::Home => self.go(self.game.back_of(self.game.screen()), now),
            Target::Door(i) => {
                let screen = match self.game.screen() {
                    Screen::Home => [
                        Screen::Free,
                        Screen::Wake,
                        Screen::Shelf,
                        Screen::Path,
                        Screen::Packs,
                    ][i],
                    Screen::Shelf => Screen::Song(view::SHELF[i]),
                    _ => return,
                };
                self.go(screen, now);
            }
            Target::Stone(stone) => match self.game.screen() {
                Screen::PackPath(pack) => {
                    if self
                        .game
                        .packs()
                        .get(pack)
                        .is_some_and(|p| p.is_open(stone))
                    {
                        self.go(Screen::PackStone { pack, stone }, now);
                    }
                }
                _ => {
                    if self.game.is_open(stone) {
                        self.go(Screen::Lesson(stone), now);
                    }
                }
            },
            Target::Tile(pack) => {
                let screen = match self.game.packs().get(pack).map(|p| p.kind) {
                    Some(PackKind::Game) => Screen::PackStone { pack, stone: 0 },
                    Some(PackKind::Course) => Screen::PackPath(pack),
                    None => return,
                };
                self.go(screen, now);
            }
            Target::Page(forward) => self.game.turn_page(forward),
            Target::Replay => {
                if !self.game.dancing() {
                    self.release_all();
                    self.game.replay(now);
                }
            }
            Target::Key(key) => {
                self.release_mouse();
                self.game.press(key, now);
                self.mouse = Some(note_of(key));
                self.out.push(Out::On(note_of(key)));
            }
        }
    }

    fn go(&mut self, screen: Screen, now: f64) {
        self.release_all();
        self.game.go(screen, now);
    }

    /// The packs changed; the notes of a screen that goes away are released.
    fn set_packs(&mut self, packs: Vec<PlayPack>, now: f64) {
        let before = self.game.screen();
        self.game.set_packs(packs, now);
        if self.game.screen() != before {
            self.release_all();
        }
    }

    fn release_mouse(&mut self) {
        if let Some(note) = self.mouse.take() {
            self.out.push(Out::Off(note));
        }
    }

    /// Let go of every note the game holds.
    fn release_all(&mut self) {
        self.release_mouse();
        self.out
            .extend(self.dance.drain(..).map(|(note, _)| Out::Off(note)));
    }

    /// One frame: the padlock's hold (`hold_down`: it or Escape is down), the game's clock
    /// and the dance's notes.
    fn frame(&mut self, now: f64, hold_down: bool) {
        if self.hold.update(hold_down, now) && !self.panel {
            self.open_panel();
        }
        let asleep = self.game.screen() == Screen::Asleep;
        let notes = self.game.tick(now);
        if !asleep && self.game.screen() == Screen::Asleep {
            self.release_all();
        }
        let (ended, sounding): (Vec<_>, Vec<_>) =
            self.dance.drain(..).partition(|&(_, end)| now >= end);
        self.dance = sounding;
        self.out
            .extend(ended.into_iter().map(|(note, _)| Out::Off(note)));
        if !self.panel {
            for i in notes {
                let note = note_of(Key::White(i));
                self.dance.push((note, now + DANCE_NOTE_SECS));
                self.out.push(Out::On(note));
            }
        }
        self.sync_mute();
    }

    fn sync_mute(&mut self) {
        let asleep = self.game.screen() == Screen::Asleep;
        if asleep != self.muted {
            self.muted = asleep;
            self.out.push(Out::Mute(asleep));
        }
    }

    fn open_panel(&mut self) {
        self.release_all();
        self.game.pause();
        self.panel = true;
    }

    fn close_panel(&mut self, now: f64) {
        self.game.resume(now);
        self.panel = false;
    }

    /// "Back to the game": a new play period.
    fn back_to_game(&mut self, now: f64) {
        self.close_panel(now);
        self.game.restart_period(now);
        self.sync_mute();
    }

    fn set_play_time(&mut self, minutes: u32, now: f64) {
        self.game.set_limit(minutes, now);
        self.sync_mute();
    }

    /// Leaving kids mode or closing the window: no note stays and the volume comes back.
    fn leave(&mut self) {
        self.release_all();
        if std::mem::take(&mut self.muted) {
            self.out.push(Out::Mute(false));
        }
    }
}

pub struct KidsScene {
    core: Core,
    /// The play time the panel shows, 0 for no limit.
    minutes: u32,
    /// The press in progress began on the padlock.
    lock_grab: bool,
    /// The volume changed and is not saved yet.
    gain_unsaved: bool,
    /// What the panel asked for in `render`; applied in `update`.
    pending: Vec<PanelAction>,
    /// The child's data folder.
    dir: Option<PathBuf>,
    /// The packs as the panel lists them, hidden ones too.
    rows: Vec<PanelRow>,
    /// The key of the pack the panel is about to remove.
    removing: Option<String>,
    /// The child's name, for the panel.
    child: Option<String>,
}

/// The packs of a child: what the game plays (the shown ones) and what the panel lists.
fn split_packs(added: &[Added]) -> (Vec<PlayPack>, Vec<PanelRow>) {
    let mut play = Vec::new();
    let mut rows = Vec::new();
    for added in added {
        let marks: BTreeMap<u32, learn::Mark> = added
            .state
            .marks
            .iter()
            .map(|(&id, mark)| (id, mark.mark()))
            .collect();
        let pack = PlayPack::new(added.key.clone(), &added.pack, &marks);
        rows.push(PanelRow {
            key: added.key.clone(),
            title: added.pack.title.clone(),
            picture: added.pack.picture,
            status: view::pack_status(pack.kind, &pack.marks),
            hidden: added.state.hidden,
        });
        if !added.state.hidden {
            play.push(pack);
        }
    }
    (play, rows)
}

/// Sound what a game asked for. `gain` is the player's volume.
pub fn play_sounds(ctx: &mut Context, sounds: Vec<Out>) {
    for out in sounds {
        let message = match out {
            Out::On(note) => MidiMessage::NoteOn {
                key: u7::new(note),
                vel: u7::new(MOUSE_VELOCITY),
            },
            Out::Off(note) => MidiMessage::NoteOff {
                key: u7::new(note),
                vel: u7::new(0),
            },
            Out::Mute(mute) => {
                let gain = if mute { 0.0 } else { ctx.config.audio_gain() };
                ctx.output_manager.connection().set_gain(gain);
                continue;
            }
        };
        ctx.output_manager
            .play_player_note(ctx.config.touch(), 0, message);
    }
}

/// How high each character jumps and tilts now, eased.
fn motions(game: &Game, now: f64, still: bool) -> ([f32; CHARACTERS], [f32; CHARACTERS]) {
    let id = WidgetId::new("kids");
    let jump = view::jump_height(game.screen());
    let lift = std::array::from_fn(|i| {
        let up = !still && game.jumping(i, now);
        tween(
            id.with("lift").with(i),
            if up { jump } else { 0.0 },
            JUMP_MS,
        )
    });
    let tilt = std::array::from_fn(|i| {
        let off = !still && game.swaying(i, now);
        tween(
            id.with("tilt").with(i),
            if off { view::SWAY } else { 0.0 },
            JUMP_MS,
        )
    });
    (lift, tilt)
}

impl KidsScene {
    /// `minutes` is the child's play time, 0 for no limit.
    pub fn new(ctx: &mut Context, minutes: u32) -> Self {
        ctx.output_manager
            .connection()
            .set_gain(ctx.config.audio_gain());
        let mut core = Core::new(get_time(), minutes);
        let dir = neothesia_core::utils::resources::user_config_dir();
        if let Some(dir) = &dir {
            core.game.set_marks(crate::profiles::kids_marks(dir));
        }
        let players = &ctx.players;
        let child = players
            .list
            .iter()
            .find(|p| p.id == players.active)
            .map(|p| p.name.clone());
        let mut scene = Self {
            core,
            minutes,
            lock_grab: false,
            gain_unsaved: false,
            pending: Vec::new(),
            dir,
            rows: Vec::new(),
            removing: None,
            child,
        };
        scene.load_packs();
        scene
    }

    /// Read the child's packs from disk, when the scene is built and after a change.
    fn load_packs(&mut self) {
        let added = self
            .dir
            .as_deref()
            .map(kids_packs::added)
            .unwrap_or_default();
        let (play, rows) = split_packs(&added);
        self.rows = rows;
        self.core.set_packs(play, get_time());
    }

    /// Hide, show or remove a pack. A failure is only logged and said to the grown-up.
    fn change_pack(
        &mut self,
        ctx: &mut Context,
        change: impl FnOnce(&std::path::Path) -> Result<(), String>,
    ) {
        let changed = self
            .dir
            .as_deref()
            .ok_or_else(|| "no data folder for this player".to_string())
            .and_then(change);
        if let Err(e) = changed {
            log::warn!("{e}");
            ctx.toast.error("Could not change the added games");
        }
        self.load_packs();
    }

    /// Save the marks of a stone that just ended. A failure never stops the game.
    fn save_marks(&mut self) {
        let Some(marks) = self.core.game.take_marks_changed() else {
            return;
        };
        let saved = neothesia_core::utils::resources::user_config_dir()
            .ok_or_else(|| "no data folder for this player".to_string())
            .and_then(|dir| crate::profiles::save_kids_marks(&dir, &marks));
        if let Err(e) = saved {
            log::warn!("{e}");
        }
    }

    /// Save the marks of pack stones that just ended. A failure never stops the game.
    fn save_pack_marks(&mut self) {
        let mut saved = false;
        while let Some((key, stone, mark)) = self.core.game.take_pack_mark() {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let done = self
                .dir
                .as_deref()
                .ok_or_else(|| "no data folder for this player".to_string())
                .and_then(|dir| kids_packs::save_mark(dir, &key, stone, mark, now));
            if let Err(e) = done {
                log::warn!("{e}");
            }
            saved = true;
        }
        if saved && let Some(dir) = &self.dir {
            // Only the panel's lines: the game already holds the mark.
            self.rows = split_packs(&kids_packs::added(dir)).1;
        }
    }

    /// Send what the game asked of the sound, and save what it asked to keep.
    fn flush(&mut self, ctx: &mut Context) {
        self.save_marks();
        self.save_pack_marks();
        play_sounds(ctx, std::mem::take(&mut self.core.out));
    }

    fn save_gain(&mut self, ctx: &mut Context) {
        if std::mem::take(&mut self.gain_unsaved) {
            ctx.config.save();
        }
    }

    fn set_play_time(&mut self, minutes: u32, ctx: &mut Context) {
        self.minutes = minutes;
        self.core.set_play_time(minutes, get_time());
        let saved = neothesia_core::utils::resources::user_config_dir()
            .ok_or_else(|| "no data folder for this player".to_string())
            .and_then(|dir| crate::profiles::save_kids_minutes(&dir, minutes));
        if let Err(e) = saved {
            log::warn!("{e}");
            ctx.toast.error("Could not save the play time");
        }
    }

    /// Apply the panel's actions; true when the grown-up leaves kids mode.
    fn apply_panel(&mut self, ctx: &mut Context) -> bool {
        for action in std::mem::take(&mut self.pending) {
            match action {
                PanelAction::Gain(gain) => {
                    ctx.config.set_audio_gain(gain);
                    if !self.core.muted {
                        ctx.output_manager
                            .connection()
                            .set_gain(ctx.config.audio_gain());
                    }
                    self.gain_unsaved = true;
                }
                PanelAction::PlayTime(minutes) => self.set_play_time(minutes, ctx),
                PanelAction::Hide(key, hidden) => {
                    self.change_pack(ctx, |dir| kids_packs::set_hidden(dir, &key, hidden));
                }
                PanelAction::AskRemove(key) => self.removing = Some(key),
                PanelAction::KeepIt => self.removing = None,
                PanelAction::Remove(key) => {
                    self.removing = None;
                    self.change_pack(ctx, |dir| kids_packs::remove(dir, &key));
                }
                PanelAction::Back => {
                    self.removing = None;
                    self.core.back_to_game(get_time());
                    self.save_gain(ctx);
                }
                PanelAction::Dismiss => {
                    self.removing = None;
                    self.core.close_panel(get_time());
                    self.save_gain(ctx);
                }
                PanelAction::Leave => {
                    self.core.leave();
                    self.save_gain(ctx);
                    return true;
                }
            }
        }
        false
    }

    /// The mouse on the game, and the hold of the padlock or Escape.
    fn read_input(&mut self, now: f64) {
        let (x, y) = vmouse();
        let layout = Layout::new(vw());
        let down = is_mouse_button_down(MouseButton::Left);
        if is_mouse_button_pressed(MouseButton::Left) && !self.core.panel {
            let target = hit(&layout, &self.core.game, x, y);
            self.lock_grab = target == Some(Target::Lock);
            if let Some(target) = target {
                self.core.click(target, now);
            }
        }
        if !down || window_focus_lost() {
            self.core.release_mouse();
            self.lock_grab = false;
        }
        let on_lock = self.lock_grab
            && target_at(&layout, self.core.game.screen(), x, y) == Some(Target::Lock);
        self.core
            .frame(now, on_lock || is_key_down(KeyCode::Escape));
    }
}

impl PlyScene for KidsScene {
    fn layout(&self) -> SceneLayout {
        SceneLayout::Stage
    }

    fn on_window_close(&mut self, ctx: &mut Context) {
        self.core.leave();
        self.flush(ctx);
        self.save_gain(ctx);
    }

    fn handle_midi_event(&mut self, _channel: u8, message: &MidiMessage) {
        if let MidiMessage::NoteOn { key, vel } = message
            && vel.as_int() > 0
        {
            self.core.midi(key.as_int(), get_time());
        }
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let leave = self.apply_panel(ctx);
        if !leave {
            self.read_input(get_time());
        }
        self.flush(ctx);
        leave.then_some(NeothesiaEvent::LeaveKids)
    }

    fn render(&mut self, ctx: &mut Context) {
        let now = get_time();
        let still = reduce_motion();
        let game = &self.core.game;
        let (lift, tilt) = motions(game, now, still);
        let scenery = Scenery {
            game,
            now,
            lift,
            tilt,
            hold: if self.core.panel {
                0.0
            } else {
                self.core.hold.fraction(now)
            },
            still,
            corners: true,
        };
        view::draw(&scenery, &Layout::new(vw()));
        if self.core.panel {
            self.pending.extend(view::panel(
                ctx.config.audio_gain(),
                self.minutes,
                game.marks(),
                PanelPacks {
                    child: self.child.as_deref(),
                    rows: &self.rows,
                    confirm: self.removing.as_deref(),
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use logic::{HOLD_SECS, Tune};

    fn core_on(screen: Screen, minutes: u32) -> Core {
        let mut core = Core::new(0.0, minutes);
        core.go(screen, 0.0);
        core
    }

    fn take(core: &mut Core) -> Vec<Out> {
        std::mem::take(&mut core.out)
    }

    const PRESS: Target = Target::Key(Key::White(2));

    #[test]
    fn a_mouse_note_is_released_on_release_panel_leave_and_screen_change() {
        let releases: [fn(&mut Core); 4] =
            [Core::release_mouse, Core::open_panel, Core::leave, |core| {
                core.click(Target::Home, 1.0)
            }];
        for release in releases {
            let mut core = core_on(Screen::Free, 0);
            core.click(PRESS, 0.0);
            assert_eq!(take(&mut core), [Out::On(64)]);
            release(&mut core);
            assert_eq!(take(&mut core), [Out::Off(64)]);
            release(&mut core);
            assert_eq!(take(&mut core), []);
        }
    }

    #[test]
    fn a_second_press_releases_the_first() {
        let mut core = core_on(Screen::Free, 0);
        core.click(PRESS, 0.0);
        core.click(Target::Key(Key::Black(0)), 0.1);
        assert_eq!(take(&mut core), [Out::On(64), Out::Off(64), Out::On(61)]);
    }

    #[test]
    fn falling_asleep_releases_and_mutes_and_back_to_the_game_unmutes() {
        let mut core = core_on(Screen::Free, 10);
        core.click(PRESS, 599.0);
        take(&mut core);
        core.frame(600.0, false);
        assert_eq!(take(&mut core), [Out::Off(64), Out::Mute(true)]);
        core.frame(601.0, false);
        assert_eq!(take(&mut core), []);
        core.open_panel();
        core.back_to_game(700.0);
        assert_eq!(take(&mut core), [Out::Mute(false)]);
        assert_eq!(core.game.screen(), Screen::Home);
    }

    #[test]
    fn leaving_while_asleep_gives_the_volume_back() {
        let mut core = core_on(Screen::Home, 10);
        core.frame(600.0, false);
        take(&mut core);
        core.leave();
        assert_eq!(take(&mut core), [Out::Mute(false)]);
    }

    fn dancing() -> Core {
        let mut core = core_on(Screen::Wake, 0);
        while let Some(i) = core.game.target() {
            core.midi(note_of(Key::White(i)), 0.0);
        }
        core.frame(0.71, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
        core
    }

    #[test]
    fn dance_notes_end_after_their_time_or_when_the_scene_leaves() {
        let mut core = dancing();
        core.frame(0.71 + DANCE_NOTE_SECS, false);
        assert_eq!(take(&mut core), [Out::Off(60)]);
        for release in [Core::leave as fn(&mut Core), Core::open_panel] {
            let mut core = dancing();
            release(&mut core);
            assert_eq!(take(&mut core), [Out::Off(60)]);
        }
        let mut core = dancing();
        core.click(Target::Home, 0.8);
        assert_eq!(take(&mut core), [Out::Off(60)]);
    }

    #[test]
    fn a_c_in_free_play_lights_the_character_of_its_octave() {
        let mut core = core_on(Screen::Free, 0);
        core.midi(60, 0.0);
        assert!(core.game.lit(Key::White(0), 0.0));
        core.midi(72, 0.1);
        assert!(core.game.lit(Key::White(7), 0.1));
        assert!(!core.game.lit(Key::White(0), 0.1));
    }

    #[test]
    fn the_panel_stops_the_game_from_taking_input() {
        let mut core = core_on(Screen::Song(Tune::Moon), 0);
        core.open_panel();
        core.midi(60, 0.0);
        core.click(PRESS, 0.0);
        assert_eq!(core.game.pos(), 0);
        assert_eq!(take(&mut core), []);
        core.close_panel(0.0);
        core.midi(72, 0.0);
        assert_eq!(core.game.pos(), 1);
    }

    #[test]
    fn holding_for_three_seconds_opens_the_panel() {
        let mut core = core_on(Screen::Home, 0);
        core.frame(0.0, true);
        core.frame(HOLD_SECS - 0.1, true);
        assert!(!core.panel);
        core.frame(HOLD_SECS, true);
        assert!(core.panel);
    }

    fn mid(r: crate::ui::layout::Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn click_at(core: &mut Core, l: &Layout, r: crate::ui::layout::Rect, now: f64) {
        let (x, y) = mid(r);
        if let Some(target) = target_at(l, core.game.screen(), x, y) {
            core.click(target, now);
        }
    }

    #[test]
    fn the_fourth_door_leads_to_the_stones_and_only_an_open_one_starts() {
        let l = Layout::new(1920.0);
        let mut core = core_on(Screen::Home, 0);
        click_at(&mut core, &l, l.home_doors[3], 0.0);
        assert_eq!(core.game.screen(), Screen::Path);
        click_at(&mut core, &l, l.stones[1], 0.0);
        assert_eq!(core.game.screen(), Screen::Path, "closed");
        click_at(&mut core, &l, l.stones[0], 0.0);
        assert_eq!(core.game.screen(), Screen::Lesson(0));
        click_at(&mut core, &l, l.home, 0.0);
        assert_eq!(core.game.screen(), Screen::Path);
        click_at(&mut core, &l, l.home, 0.0);
        assert_eq!(core.game.screen(), Screen::Home);
    }

    #[test]
    fn the_ear_button_starts_the_listening_again() {
        let l = Layout::new(1920.0);
        let mut core = core_on(Screen::Path, 0);
        core.game.set_marks([learn::Mark::Alone; learn::STONES]);
        core.click(Target::Stone(2), 0.0);
        core.frame(0.81, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
        click_at(&mut core, &l, l.replay_button(false), 0.9);
        assert_eq!(take(&mut core), [Out::Off(60)]);
        core.frame(1.71, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
    }

    fn singing() -> Core {
        let mut core = core_on(Screen::Lesson(0), 10);
        core.frame(0.81, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
        core
    }

    #[test]
    fn sung_notes_are_released_on_panel_leave_and_screen_change() {
        let releases: [fn(&mut Core); 3] = [Core::open_panel, Core::leave, |core| {
            core.click(Target::Home, 0.9)
        }];
        for release in releases {
            let mut core = singing();
            release(&mut core);
            assert_eq!(take(&mut core), [Out::Off(60)]);
        }
    }

    #[test]
    fn a_sung_note_is_released_when_play_time_ends() {
        let mut core = core_on(Screen::Lesson(0), 10);
        core.frame(599.9, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
        core.frame(600.0, false);
        assert_eq!(take(&mut core), [Out::Off(60), Out::Mute(true)]);
    }

    #[test]
    fn the_panel_holds_the_lesson_and_closing_it_sings_again() {
        let mut core = core_on(Screen::Lesson(0), 0);
        core.open_panel();
        core.frame(5.0, false);
        assert_eq!(take(&mut core), []);
        core.close_panel(5.0);
        core.frame(5.81, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
    }

    #[test]
    fn clicks_land_on_what_the_screen_shows() {
        let l = Layout::new(1920.0);
        let at = |screen, r: crate::ui::layout::Rect| {
            target_at(&l, screen, r.x + r.w / 2.0, r.y + r.h / 2.0)
        };
        assert_eq!(at(Screen::Home, l.lock), Some(Target::Lock));
        assert_eq!(at(Screen::Home, l.home), None);
        assert_eq!(at(Screen::Free, l.home), Some(Target::Home));
        assert_eq!(at(Screen::Home, l.home_doors[1]), Some(Target::Door(1)));
        assert_eq!(at(Screen::Path, l.stones[4]), Some(Target::Stone(4)));
        assert_eq!(
            at(Screen::Lesson(0), l.replay_button(true)),
            Some(Target::Replay)
        );
        assert_eq!(
            at(Screen::Lesson(2), l.replay_button(false)),
            Some(Target::Replay)
        );
        assert_eq!(
            at(Screen::Lesson(2), l.whites[0]),
            Some(Target::Key(Key::White(0)))
        );
        assert_eq!(at(Screen::Shelf, l.doors[2]), Some(Target::Door(2)));
        assert_eq!(
            at(Screen::Wake, l.blacks[0]),
            Some(Target::Key(Key::Black(0)))
        );
        assert_eq!(at(Screen::Asleep, l.whites[0]), None);
        assert_eq!(at(Screen::Home, l.whites[0]), None);
    }

    fn stone(activity: Activity, notes: &[u8]) -> kids_pack::Stone {
        kids_pack::Stone {
            id: 1,
            activity,
            notes: notes.to_vec(),
        }
    }

    fn added(key: &str, kind: PackKind, hidden: bool) -> Added {
        Added {
            key: key.into(),
            pack: kids_pack::Pack {
                format: kids_pack::FORMAT,
                id: key.into(),
                kind,
                title: "Au clair de la lune".into(),
                age: 4,
                picture: kids_pack::Picture::Moon,
                stones: vec![stone(Activity::Learn, &[0, 1])],
            },
            state: kids_packs::State {
                hidden,
                ..Default::default()
            },
        }
    }

    #[test]
    fn hidden_packs_are_listed_but_not_played() {
        let (play, rows) = split_packs(&[
            added("aaaaaaaa", PackKind::Game, false),
            added("bbbbbbbb", PackKind::Course, true),
        ]);
        assert_eq!(play.len(), 1);
        assert_eq!(play[0].key, "aaaaaaaa");
        assert_eq!(rows.len(), 2);
        assert!(rows[1].hidden);
    }

    #[test]
    fn the_fifth_door_is_there_only_with_a_pack_and_leads_to_the_shelf() {
        let l = Layout::new(1920.0);
        let mut core = core_on(Screen::Home, 0);
        let (x, y) = mid(l.five_doors[4]);
        assert_ne!(
            hit(&l, &core.game, x, y),
            Some(Target::Door(4)),
            "four doors"
        );
        let (x3, y3) = mid(l.home_doors[3]);
        assert_eq!(hit(&l, &core.game, x3, y3), Some(Target::Door(3)));

        let (play, _) = split_packs(&[added("aaaaaaaa", PackKind::Course, false)]);
        core.set_packs(play, 0.0);
        let click = |core: &mut Core, r: crate::ui::layout::Rect| {
            let (x, y) = mid(r);
            if let Some(target) = hit(&l, &core.game, x, y) {
                core.click(target, 0.0);
            }
        };
        click(&mut core, l.five_doors[4]);
        assert_eq!(core.game.screen(), Screen::Packs);
        click(&mut core, l.tiles[1]);
        assert_eq!(core.game.screen(), Screen::Packs, "an empty place");
        click(&mut core, l.tiles[0]);
        assert_eq!(core.game.screen(), Screen::PackPath(0));
        click(&mut core, l.pack_stones(1)[0]);
        assert_eq!(core.game.screen(), Screen::PackStone { pack: 0, stone: 0 });
        click(&mut core, l.home);
        assert_eq!(core.game.screen(), Screen::PackPath(0));
        click(&mut core, l.home);
        assert_eq!(core.game.screen(), Screen::Packs);
        click(&mut core, l.home);
        assert_eq!(core.game.screen(), Screen::Home);
    }

    #[test]
    fn a_pack_taken_away_while_it_sings_releases_its_note() {
        let mut core = core_on(Screen::Home, 0);
        let (play, _) = split_packs(&[added("aaaaaaaa", PackKind::Game, false)]);
        core.set_packs(play, 0.0);
        core.click(Target::Tile(0), 0.0);
        core.frame(0.81, false);
        assert_eq!(take(&mut core), [Out::On(60)]);
        core.open_panel();
        core.set_packs(Vec::new(), 1.0);
        assert_eq!(core.game.screen(), Screen::Home);
        assert_eq!(take(&mut core), [Out::Off(60)]);
    }
}
