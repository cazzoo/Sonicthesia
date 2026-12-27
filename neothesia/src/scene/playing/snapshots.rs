//! Snapshot writers for the play view, drawn offscreen with fixture state.
//!
//! `PLAY_PNG_DIR=$PWD/target/b6-shots cargo test -p neothesia write_play_pngs -- --ignored`
//! (an absolute path: tests run inside `neothesia/`). Free Play's writer is in
//! `scene/free_play/snapshots.rs` and shares [`render_png`].

use super::*;
use crate::common::{HandSelection, SessionConfig};
use crate::scene::play_hud::layout::hud_layout;
use crate::scene::play_hud::panels::Control;
use crate::ui::kit::input::FrameInput;
use crate::ui::theme::stage_theme;
use neothesia_core::design::studio::{ThemeKind, text_scale, with_text_scale};

/// One stage drawn offscreen, `w` virtual px wide: `draw` runs once per frame between the
/// kit's and the canvas' frame calls. `hover` puts the pointer on that virtual point.
pub(crate) fn render_png(
    w: f32,
    kind: ThemeKind,
    pct: u16,
    hover: Option<(f32, f32)>,
    draw: impl FnMut(),
) -> image::RgbaImage {
    let window = (w, crate::gfx::VIRTUAL_H);
    render_window_png(window, w, kind, pct, hover, draw)
}

/// Like [`render_png`] for a window of `window` points showing a canvas `w` px wide.
fn render_window_png(
    window: (f32, f32),
    w: f32,
    kind: ThemeKind,
    pct: u16,
    hover: Option<(f32, f32)>,
    mut draw: impl FnMut(),
) -> image::RgbaImage {
    use crate::gfx;
    crate::ui::kit::reset();
    // Opening animations snap, so every popover is fully shown in the first frames.
    crate::ui::theme::set_reduce_motion(true);
    let image = with_text_scale(pct, || {
        crate::ui::theme::with_theme(stage_theme(kind), || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(window.0, window.1))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|ui| {
                    let ctx = ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(w);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw();
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            if let Some((x, y)) = hover {
                harness.hover_at(egui::pos2(x, y));
            }
            harness.run();
            harness.render().expect("offscreen render")
        })
    });
    crate::ui::theme::set_reduce_motion(false);
    crate::ui::kit::reset();
    image
}

/// Beats in the four-bar phrase the fixture repeats, and how many times it is played.
const PHRASE_BEATS: u32 = 12;
const PHRASES: u32 = 18;

/// The phrase played over the whole song, so the note map has something to show: the first
/// time as written, then moved up or down and, in the middle and near the end, much busier.
/// The right hand rests for two phrases.
fn over_the_song(notes: &[(u32, u8, u32)], right: bool) -> Vec<(u32, u8, u32)> {
    const SHIFT: [i8; 6] = [0, 2, 5, -3, 7, 0];
    (0..PHRASES)
        .filter(|&i| !(right && (i == 5 || i == 6)))
        .flat_map(|i| {
            let shift = SHIFT[i as usize % SHIFT.len()];
            let busy = matches!(i, 8..=10 | 15..=16);
            notes.iter().flat_map(move |&(start, pitch, len)| {
                let at = i * PHRASE_BEATS + start;
                let pitch = pitch.saturating_add_signed(shift);
                // Busy phrases turn each long note into a wide chord.
                let more = (busy && len > 1)
                    .then(|| [-9, -5, 7].map(|by| (at, pitch.saturating_add_signed(by), 1)));
                [(at, pitch, if busy { 1 } else { len })]
                    .into_iter()
                    .chain(more.into_iter().flatten())
            })
        })
        .collect()
}

/// A format-1 file named `name`: a right hand and a left hand in 3/4 at 120 bpm, about two
/// minutes long.
fn phrase_song(name: &str) -> Song {
    const BEAT: u32 = 480;
    // (start beat, pitch, beats)
    let right: [(u32, u8, u32); 7] = [
        (0, 78, 2),
        (2, 76, 1),
        (3, 79, 3),
        (6, 74, 2),
        (8, 72, 1),
        (9, 71, 2),
        (10, 72, 2),
    ];
    let left: [(u32, u8, u32); 9] = [
        (0, 43, 1),
        (1, 59, 2),
        (3, 38, 1),
        (4, 57, 2),
        (6, 45, 1),
        (7, 60, 2),
        (9, 40, 1),
        (10, 59, 2),
        (11, 62, 1),
    ];
    let track = |notes: &[(u32, u8, u32)], channel: u8, meta: &[u8]| {
        let mut events: Vec<(u32, bool, u8)> = Vec::new();
        for &(start, pitch, len) in notes {
            events.push((start * BEAT, true, pitch));
            events.push(((start + len) * BEAT - 20, false, pitch));
        }
        events.sort_by_key(|e| (e.0, e.1));
        let mut t = meta.to_vec();
        let mut at = 0;
        for (tick, on, pitch) in events {
            let mut delta = vec![];
            let mut v = tick - at;
            delta.insert(0, (v & 0x7F) as u8);
            while v > 0x7F {
                v >>= 7;
                delta.insert(0, ((v & 0x7F) as u8) | 0x80);
            }
            t.extend(delta);
            t.extend([
                if on { 0x90 } else { 0x80 } | channel,
                pitch,
                if on { 80 } else { 0 },
            ]);
            at = tick;
        }
        t.extend([0, 0xFF, 0x2F, 0]);
        t
    };
    let mut bytes = b"MThd".to_vec();
    bytes.extend([0, 0, 0, 6, 0, 1, 0, 2, 0x01, 0xE0]);
    let time_signature = [0, 0xFF, 0x58, 4, 3, 2, 24, 8];
    let (right, left) = (over_the_song(&right, true), over_the_song(&left, false));
    for t in [track(&right, 0, &time_signature), track(&left, 1, &[])] {
        bytes.extend(b"MTrk");
        bytes.extend((t.len() as u32).to_be_bytes());
        bytes.extend(t);
    }
    Song::new(midi_file::MidiFile::from_bytes(name, &bytes).expect("the fixture is a valid file"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Play,
    Paused,
    Practice,
    Lesson,
    Volume,
    Settings,
    Idle,
    /// The right hand alone, chosen with the Hands control.
    RightHand,
    /// Solfège names everywhere, coloured by hand.
    Solfege,
    /// One colour per note, the left hand's bars hollow.
    PerNote,
    /// The road in perspective.
    Highway,
    /// The road with names, one colour per note.
    HighwayNotes,
    /// The scrolling staff.
    Sheet,
    /// The staff with names on the heads.
    SheetNames,
    /// The staff in a passage full of notes.
    SheetDense,
    /// The staff above the falling notes.
    Duo,
    /// Notes running towards an upright keyboard.
    SideScroll,
    /// The same with names.
    SideNames,
    /// Keys filling up under the visualiser.
    Keys,
    /// The same with names.
    KeysNames,
    /// One colour per note.
    KeysPerNote,
    /// A small window: tall keys and no visualiser.
    KeysSmall,
    /// The popover with every note view, on the narrowest canvas.
    Views,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            State::Play => "play",
            State::Paused => "paused",
            State::Practice => "practice",
            State::Lesson => "lesson",
            State::Volume => "volume",
            State::Settings => "settings",
            State::Idle => "idle",
            State::RightHand => "right-hand",
            State::Solfege => "solfege",
            State::PerNote => "per_note",
            State::Highway => "highway",
            State::HighwayNotes => "highway-notes",
            State::Sheet => "sheet",
            State::SheetNames => "sheet-names",
            State::SheetDense => "sheet-dense",
            State::Duo => "duo",
            State::SideScroll => "side-scroll",
            State::SideNames => "side-scroll-names",
            State::Keys => "keys",
            State::KeysNames => "keys-names",
            State::KeysPerNote => "keys-per_note",
            State::KeysSmall => "keys-small",
            State::Views => "views",
        }
    }
}

struct Shot {
    state: State,
    kind: ThemeKind,
    width: f32,
    pct: u16,
}

impl Shot {
    /// `play-<state>-<theme>[-<w>][-130].png`
    fn file_name(&self) -> String {
        let theme = match self.kind {
            ThemeKind::Dark => "dark",
            ThemeKind::Light => "light",
            ThemeKind::HighContrast => "high_contrast",
        };
        let width = if self.width == 1920.0 {
            String::new()
        } else {
            format!("-{}", self.width as u32)
        };
        let scale = if self.pct == 100 {
            String::new()
        } else {
            format!("-{}", self.pct)
        };
        format!("play-{}-{theme}{width}{scale}.png", self.state.name())
    }
}

fn shots() -> Vec<Shot> {
    let themes = [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast];
    let mut out = Vec::new();
    for state in [
        State::Play,
        State::Paused,
        State::Practice,
        State::Lesson,
        State::Volume,
        State::Settings,
        State::Idle,
    ] {
        for kind in themes {
            out.push(Shot {
                state,
                kind,
                width: 1920.0,
                pct: 100,
            });
        }
    }
    for width in [1440.0, 2560.0] {
        out.push(Shot {
            state: State::Play,
            kind: ThemeKind::Dark,
            width,
            pct: 100,
        });
    }
    out.push(Shot {
        state: State::Play,
        kind: ThemeKind::HighContrast,
        width: 1920.0,
        pct: 130,
    });
    out.push(Shot {
        state: State::RightHand,
        kind: ThemeKind::Dark,
        width: 1920.0,
        pct: 100,
    });
    for (kind, width) in [
        (ThemeKind::Dark, 1920.0),
        (ThemeKind::Dark, 1440.0),
        (ThemeKind::Light, 1920.0),
        (ThemeKind::HighContrast, 1920.0),
    ] {
        out.push(Shot {
            state: State::Highway,
            kind,
            width,
            pct: 100,
        });
    }
    out.push(Shot {
        state: State::Settings,
        kind: ThemeKind::Dark,
        width: 1440.0,
        pct: 130,
    });
    for state in [State::Solfege, State::PerNote, State::HighwayNotes] {
        out.push(Shot {
            state,
            kind: ThemeKind::Dark,
            width: 1920.0,
            pct: 100,
        });
    }
    for (state, kind, width) in [
        (State::Sheet, ThemeKind::Dark, 1920.0),
        (State::Sheet, ThemeKind::Dark, 1440.0),
        (State::Sheet, ThemeKind::Light, 1920.0),
        (State::Sheet, ThemeKind::HighContrast, 1920.0),
        (State::SheetNames, ThemeKind::Dark, 1920.0),
        (State::SheetDense, ThemeKind::Dark, 1920.0),
        (State::Duo, ThemeKind::Dark, 1920.0),
        (State::Duo, ThemeKind::Dark, 1440.0),
        (State::SideScroll, ThemeKind::Dark, 1920.0),
        (State::SideScroll, ThemeKind::Dark, 1440.0),
        (State::SideScroll, ThemeKind::Light, 1920.0),
        (State::SideNames, ThemeKind::Dark, 1920.0),
        (State::Keys, ThemeKind::Dark, 1920.0),
        (State::Keys, ThemeKind::Dark, 2560.0),
        (State::Keys, ThemeKind::Light, 1920.0),
        (State::KeysNames, ThemeKind::Dark, 1920.0),
        (State::KeysPerNote, ThemeKind::Dark, 1920.0),
        (State::KeysSmall, ThemeKind::Dark, 1920.0),
    ] {
        out.push(Shot {
            state,
            kind,
            width,
            pct: 100,
        });
    }
    out.push(Shot {
        state: State::Views,
        kind: ThemeKind::Dark,
        width: 1440.0,
        pct: 130,
    });
    out
}

fn lesson_play() -> crate::scene::courses::LessonPlay {
    crate::scene::courses::LessonPlay {
        active: crate::course::Hands::Right,
        rh_track: 0,
        lh_track: 1,
        learn_mode: true,
        speed: 0.6,
        label: "Lesson 3 \u{b7} Right hand, slow".to_string(),
        song_key: "lesson:snapshots/three".to_string(),
        time_offset: 0.0,
    }
}

fn scene_for(state: State) -> PlyPlayingScene {
    use neothesia_core::config::{KeyNames, NoteColours, NoteNaming, NoteView};
    let mut config = Config::for_tests();
    if matches!(state, State::Highway | State::HighwayNotes) {
        config.set_note_view(NoteView::Highway);
    }
    if matches!(state, State::Sheet | State::SheetNames | State::SheetDense) {
        config.set_note_view(NoteView::Sheet);
    }
    if state == State::Duo {
        config.set_note_view(NoteView::SheetFalling);
    }
    if matches!(state, State::SideScroll | State::SideNames) {
        config.set_note_view(NoteView::SideScroll);
    }
    if matches!(
        state,
        State::Keys | State::KeysNames | State::KeysPerNote | State::KeysSmall
    ) {
        config.set_note_view(NoteView::KeysOnly);
    }
    if state == State::Views {
        config.set_note_view(NoteView::KeysOnly);
    }
    if matches!(
        state,
        State::SideNames | State::KeysNames | State::KeysPerNote
    ) {
        config.set_note_naming(NoteNaming::Solfege);
        config.set_key_names(KeyNames::All);
        config.set_note_labels(true);
    }
    if state == State::KeysPerNote {
        config.set_note_colours(NoteColours::PerNote);
    }
    if state == State::SheetNames {
        config.set_key_names(KeyNames::All);
        config.set_note_labels(true);
    }
    if matches!(state, State::Solfege | State::PerNote | State::HighwayNotes) {
        config.set_note_naming(NoteNaming::Solfege);
        config.set_key_names(KeyNames::All);
        config.set_note_labels(true);
    }
    if matches!(state, State::PerNote | State::HighwayNotes) {
        config.set_note_colours(NoteColours::PerNote);
    }
    let mut scene = if state == State::Lesson {
        PlyPlayingScene::new_lesson_with_config(
            phrase_song("Ode to Joy.mid"),
            lesson_play(),
            &config,
        )
    } else {
        let mut scene = PlyPlayingScene::with_config(
            phrase_song("Erik Satie - Gymnop\u{e9}die No. 1.mid"),
            &SessionConfig::default(),
            &config,
        );
        // Practice shows a right-hand choice: the map and the notes of the left are faint.
        scene.set_hands(if matches!(state, State::Practice | State::RightHand) {
            HandSelection::Right
        } else {
            HandSelection::Both
        });
        scene
    };
    scene.build_waterfall(&config);
    scene.sync_sheet();
    scene.sheet.wait();
    scene
}

/// What the HUD shows for `state`, on top of the song at its fixture time.
fn pose(view: &mut HudView, state: State) {
    view.playback_time = 72.0;
    view.song_length = 113.0;
    view.score = 48_250;
    view.streak = 24;
    view.accuracy = 96.4;
    view.gain = 0.8;
    match state {
        State::Play
        | State::Idle
        | State::RightHand
        | State::Solfege
        | State::PerNote
        | State::Highway
        | State::HighwayNotes
        | State::Sheet
        | State::SheetNames
        | State::SheetDense
        | State::Duo
        | State::SideScroll
        | State::SideNames
        | State::Keys
        | State::KeysNames
        | State::KeysPerNote
        | State::KeysSmall => {}
        State::Paused => {
            view.paused = true;
            view.modal = Modal::Pause;
        }
        State::Practice => {
            view.speed = 0.75;
            view.wait_mode = true;
            view.looper = Some((70.0, 76.0));
            view.waiting_notes = vec![79];
        }
        State::Lesson => {
            view.playback_time = -1.5;
            view.song_length = 48.0;
            view.score = 0;
            view.streak = 0;
            view.accuracy = 0.0;
        }
        State::Volume => {
            view.paused = true;
            view.modal = Modal::Volume;
        }
        State::Settings | State::Views => {
            view.paused = true;
            view.modal = Modal::Settings;
        }
    }
}

fn render_shot(shot: &Shot) -> image::RgbaImage {
    let (w, state, pct) = (shot.width, shot.state, shot.pct);
    let mut scene = scene_for(state);
    // The Wait button is hovered with its tooltip up (the lesson's is locked).
    let hover = matches!(state, State::Play | State::Lesson).then(|| {
        let layout = with_text_scale(pct, || {
            hud_layout(w, 1080.0, scene.keyboard_top(), text_scale())
        });
        layout.wait.center()
    });
    let alpha = if state == State::Idle { 0.3 } else { 1.0 };
    scene
        .hud
        .pose(alpha, hover.map(|_| (Control::Wait, 0.6)), 0.0);
    let new_view = matches!(
        state,
        State::SideScroll
            | State::SideNames
            | State::Keys
            | State::KeysNames
            | State::KeysPerNote
            | State::KeysSmall
            | State::Views
    );
    // A small window shows the same canvas in fewer points.
    let window = if state == State::KeysSmall {
        (1280.0, 720.0)
    } else {
        (w, 1080.0)
    };
    render_window_png(window, w, shot.kind, pct, hover, || {
        // The keys follow the canvas width.
        scene.piano_keyboard.update_window_size();
        if state != State::Lesson && !new_view {
            for note in [72, 79] {
                scene.piano_keyboard.handle_note_event(note, 90);
            }
            scene.piano_keyboard.update(1.0);
        }
        if let Some(waterfall) = &mut scene.waterfall {
            waterfall.update(match state {
                State::Lesson => -0.4,
                // Well into the song, where the staff has a past; the ninth phrase is busy.
                State::Sheet | State::SheetNames | State::Duo => 8.05,
                State::SheetDense => 50.6,
                State::SideScroll | State::SideNames => 47.3,
                State::Keys
                | State::KeysNames
                | State::KeysPerNote
                | State::KeysSmall
                | State::Views => 51.15,
                _ => 1.7,
            });
        }
        scene.place_keyboard();
        if new_view {
            // Visualiser and sparks as they move.
            crate::ui::theme::set_reduce_motion(false);
            let playing = scene
                .waterfall
                .as_ref()
                .map(|w| (w.current_time(), w.get_active_notes()));
            if let Some((now, playing)) = playing {
                scene.playback_time = now;
                for (note, velocity) in playing {
                    scene.piano_keyboard.handle_note_event(note, velocity);
                }
                scene.piano_keyboard.update(1.0);
            }
        }
        scene.feed_key_hands();
        scene.feedback = Feedback::default();
        if state == State::SideScroll
            && let Some(note) = scene
                .waterfall
                .as_ref()
                .and_then(|w| w.get_active_notes().first().map(|n| n.0))
            && let Some(anchor) = scene.piano_keyboard.key_anchor(note)
        {
            scene.feedback.push_hit(TimingQuality::Perfect, anchor);
        }
        if state == State::Play
            && let Some(anchor) = scene.piano_keyboard.key_anchor(79)
        {
            scene.feedback.push_hit(TimingQuality::Perfect, anchor);
        }
        let mut view = scene.hud_view();
        pose(&mut view, state);
        scene.draw(&view);
    })
}

/// `PLAY_PNG_DIR=$PWD/target/b6-shots cargo test -p neothesia write_play_pngs -- --ignored`
#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_play_pngs() {
    let out = std::env::var_os("PLAY_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set PLAY_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    for shot in shots() {
        render_shot(&shot).save(out.join(shot.file_name())).unwrap();
    }
}
