//! Drawing the "Who's playing?" screen.

use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, radius, space};

use super::data::{Card, CardSize, Choice, GAP, Move, PickerState, ROWS_SHOWN, show_row};
use crate::gfx::{
    KeyCode, draw_circle, draw_rounded_rectangle, draw_styled, draw_styled_ellipsized, ellipsize,
    text_width,
};
use crate::scene::kids;
use crate::ui::kit::button::{lerp, with_alpha};
use crate::ui::kit::containers::{scroll_area_on, scroll_start_at, scroll_to};
use crate::ui::kit::display::{
    BADGE_H, badge_label, kbd, logo_mark, nickname_avatar, nickname_palette_index,
    paint_dashed_rect,
};
use crate::ui::kit::focus;
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::{WidgetId, interact, paint_focus_ring};
use crate::ui::layout::Rect;
use crate::ui::new_player::{NewPlayerAction, NewPlayerDialog};
use crate::ui::theme::{c, theme};

const HEADER_H: f32 = 96.0;
const FOOTER_H: f32 = 96.0;
const PAGE_PAD: f32 = 56.0;
const LOGO: f32 = 32.0;
const LOGO_GAP: f32 = 14.0;
/// Room around the grid for the focus ring of its cards.
const RING_ROOM: f32 = 8.0;

const CARD_RADIUS: f32 = radius::HERO;
const CARD_PAD_X: f32 = 24.0;
const CARD_PAD_BOTTOM: f32 = 20.0;
const CARD_GAP: f32 = 10.0;
const AVATAR: f32 = 96.0;
const PLUS: f32 = 36.0;
/// Gap between the top of a child's card and the top of their character.
const CHARACTER_TOP_GAP: f32 = 24.0;

const NOTES_W: f32 = 128.0;
const NOTE_W: f32 = 28.0;
const NOTE_RADIUS: f32 = 7.0;
const NOTE_DIM: f32 = 0.45;

/// Falling notes, as (x, top, height); top and height are shares of the space above the
/// avatar. Cards take the patterns in turn.
const NOTES: [[(f32, f32, f32); 3]; 4] = [
    [(2.0, 0.0, 0.40), (34.0, 0.29, 0.345), (98.0, 0.115, 0.48)],
    [(66.0, 0.0, 0.37), (2.0, 0.155, 0.48), (98.0, 0.42, 0.405)],
    [(34.0, 0.0, 0.48), (98.0, 0.25, 0.33), (2.0, 0.48, 0.345)],
    [(98.0, 0.0, 0.34), (34.0, 0.18, 0.42), (66.0, 0.46, 0.345)],
];

/// The screen's own state, besides the cards.
#[derive(Default)]
pub struct PickerUi {
    pub dialog: Option<NewPlayerDialog>,
    /// How far the grid is scrolled.
    offset: f32,
    /// The first frame has been drawn.
    started: bool,
}

pub(crate) fn tile_id(i: usize) -> WidgetId {
    WidgetId::new("picker").with("tile").with(i)
}

fn scroll_id() -> WidgetId {
    WidgetId::new("picker").with("grid")
}

/// Where the parts of the screen go.
pub(crate) struct Geometry {
    size: CardSize,
    cx: f32,
    title_y: f32,
    /// The viewport of the grid, ring room included.
    pub view: Rect,
    content_h: f32,
}

impl Geometry {
    pub(crate) fn new(state: &PickerState, width: f32) -> Self {
        let size = state.card_size(width - 2.0 * PAGE_PAD);
        let title_h = TextStyle::Display.spec().line_height;
        let rows = state.rows();
        let shown = rows.min(ROWS_SHOWN) as f32;
        let grid_h = shown * size.h + (shown - 1.0) * GAP;
        let main_h = crate::gfx::VIRTUAL_H - HEADER_H - FOOTER_H;
        let block = title_h + size.title_gap + grid_h;
        let title_y = HEADER_H + ((main_h - block) / 2.0).max(0.0);
        let grid_y = title_y + title_h + size.title_gap;
        let view_h = if rows > ROWS_SHOWN {
            crate::gfx::VIRTUAL_H - FOOTER_H - grid_y + RING_ROOM
        } else {
            grid_h + 2.0 * RING_ROOM
        };
        let all = rows as f32 * size.h + (rows as f32 - 1.0) * GAP;
        Self {
            size,
            cx: width / 2.0,
            title_y,
            view: Rect::new(0.0, grid_y - RING_ROOM, width, view_h),
            content_h: if rows > ROWS_SHOWN {
                all + 2.0 * RING_ROOM
            } else {
                view_h
            },
        }
    }

    /// Tile `i` with the grid scrolled by `offset`.
    pub(crate) fn tile(&self, state: &PickerState, i: usize, offset: f32) -> Rect {
        state.card_rect(i, self.size, self.cx, self.view.y + RING_ROOM - offset)
    }
}

/// Draw the screen `width` wide. Returns the change of player that was asked for. Call inside
/// the kit frame.
pub fn draw(state: &mut PickerState, ui: &mut PickerUi, width: f32) -> Option<PickerChoice> {
    let p = theme();
    crate::gfx::draw_rectangle(0.0, 0.0, width, crate::gfx::VIRTUAL_H, c(p.bg));
    let g = Geometry::new(state, width);

    if ui.dialog.is_none() {
        keyboard(state, ui, &g);
    }
    header();
    title(&g);
    let mut chosen = None;
    let scroll = scroll_area_on(scroll_id(), g.view, g.content_h, p.bg, |content| {
        let offset = g.view.y - content.y;
        for i in 0..state.tiles() {
            let rect = g.tile(state, i, offset);
            let res = interact(tile_id(i), rect, true, true);
            match state.cards.get(i) {
                Some(card) => player_card(rect, card, i, state.selected == i, res.visual.hover),
                None => new_player_tile(rect, state.selected == i, res.visual.hover),
            }
            // The selection is always ringed here, keyboard or not.
            if res.focused && ui.dialog.is_none() {
                paint_focus_ring(rect.inset(-2.0), CARD_RADIUS + 2.0, c(theme().bg));
            }
            if res.clicked {
                chosen = Some(i);
            }
        }
    });
    ui.offset = scroll.offset;
    footer(width);

    if let Some(dialog) = ui.dialog.as_mut() {
        return match dialog.draw() {
            Some(NewPlayerAction::Create { name, kids }) => {
                ui.dialog = None;
                Some(PickerChoice::Create { name, kids })
            }
            Some(NewPlayerAction::Cancel) => {
                ui.dialog = None;
                None
            }
            None => None,
        };
    }
    let i = chosen?;
    state.selected = i;
    match state.choice(i) {
        Choice::Play(id) => Some(PickerChoice::Play(id)),
        Choice::NewPlayer => {
            ui.dialog = Some(NewPlayerDialog::new());
            None
        }
    }
}

/// What the screen asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum PickerChoice {
    Play(String),
    Create { name: String, kids: bool },
}

/// Keep focus and selection together, and move both with the arrows.
fn keyboard(state: &mut PickerState, ui: &mut PickerUi, g: &Geometry) {
    let focused = (0..state.tiles()).find(|&i| focus::is_focused(tile_id(i)));
    let mut selected = focused.unwrap_or(state.selected);
    let arrows = [
        (KeyCode::Left, Move::Left),
        (KeyCode::Right, Move::Right),
        (KeyCode::Up, Move::Up),
        (KeyCode::Down, Move::Down),
    ];
    let mut moved = false;
    for (key, to) in arrows {
        // Taken here: the kit's own arrow search does not know the grid.
        if focus::consume(key) {
            selected = state.moved(selected, to);
            moved = true;
        }
    }
    // Tab moves the kit's focus; bring its card into view too. A click must not: the card
    // would slide from under the pointer.
    moved |= selected != state.selected && focus::keyboard_mode();
    state.selected = selected;
    if moved || focused != Some(selected) {
        focus::focus(tile_id(selected));
    }
    let first = !std::mem::replace(&mut ui.started, true);
    if moved || first {
        let top = g.tile(state, selected, 0.0).y - g.view.y;
        let offset = show_row(ui.offset, top, g.size.h, g.view.h, RING_ROOM);
        if first {
            scroll_start_at(scroll_id(), offset);
        } else {
            scroll_to(scroll_id(), offset);
        }
    }
}

fn header() {
    let y = (HEADER_H - LOGO) / 2.0;
    logo_mark(PAGE_PAD, y, LOGO);
    let lh = TextStyle::H2.spec().line_height;
    draw_styled(
        "Sonicthesia",
        PAGE_PAD + LOGO + LOGO_GAP,
        y + (LOGO - lh) / 2.0,
        TextStyle::H2,
        c(theme().text),
    );
}

fn centered(text: &str, cx: f32, y: f32, max_w: f32, style: TextStyle, color: crate::gfx::Color) {
    let shown = ellipsize(text, style, max_w);
    let w = text_width(&shown, style);
    draw_styled_ellipsized(text, cx - w / 2.0, y, max_w, style, color);
}

fn title(g: &Geometry) {
    centered(
        "Who\u{2019}s playing?",
        g.cx,
        g.title_y,
        2.0 * g.cx - 2.0 * PAGE_PAD,
        TextStyle::Display,
        c(theme().text),
    );
}

fn footer(width: f32) {
    let style = TextStyle::Small;
    let (gap, wide) = (space::S12, space::S16 + 2.0 * space::S12);
    let (choose, play) = ("Choose", "Play");
    let keys = |k: &str| crate::ui::kit::display::kbd_width(k);
    let total = keys("\u{2190}")
        + keys("\u{2192}")
        + keys("Enter")
        + text_width(choose, style)
        + text_width(play, style)
        + 3.0 * gap
        + wide;
    let cy = crate::gfx::VIRTUAL_H - FOOTER_H / 2.0;
    let key_y = cy - crate::ui::kit::display::KBD_H / 2.0;
    let text_y = cy - style.spec().line_height / 2.0;
    let muted = c(theme().text_muted);
    let mut x = (width - total) / 2.0;
    x = kbd((x, key_y), "\u{2190}").right() + gap;
    x = kbd((x, key_y), "\u{2192}").right() + gap;
    x += draw_styled(choose, x, text_y, style, muted) + wide;
    x = kbd((x, key_y), "Enter").right() + gap;
    draw_styled(play, x, text_y, style, muted);
}

fn card_fill(selected: bool, hover: f32) -> crate::gfx::Color {
    let p = theme();
    if selected {
        c(p.surface_hover)
    } else {
        lerp(c(p.surface), c(p.surface_raised), hover)
    }
}

fn notes(area: Rect, pattern: usize, palette: usize, alpha: f32) {
    let color = c(NOTE_PALETTE[palette % NOTE_PALETTE.len()]);
    for &(x, top, h) in &NOTES[pattern % NOTES.len()] {
        draw_rounded_rectangle(
            area.x + x,
            area.y + top * area.h,
            NOTE_W,
            h * area.h,
            NOTE_RADIUS,
            with_alpha(color, alpha),
        );
    }
}

fn player_card(rect: Rect, card: &Card, index: usize, selected: bool, hover: f32) {
    let p = theme();
    // A child's card is the night blue of their world, in every theme.
    let fill = if card.kids {
        let lift = if selected { 0.08 } else { 0.05 * hover };
        lerp(kids::NIGHT_BLUE, kids::CREAM, lift)
    } else {
        card_fill(selected, hover)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, CARD_RADIUS, fill);
    let (name_color, detail_color) = if card.kids {
        (kids::CREAM, kids::CREAM)
    } else {
        (c(p.text), c(p.text_muted))
    };
    let cx = rect.x + rect.w / 2.0;
    let text_w = rect.w - 2.0 * CARD_PAD_X;
    let name_h = TextStyle::H2.spec().line_height;
    let detail_h = TextStyle::Small.spec().line_height;
    // From the bottom up; the notes take what is left.
    let chip_y = rect.bottom() - CARD_PAD_BOTTOM - BADGE_H;
    let detail_y = chip_y - CARD_GAP - detail_h;
    let name_y = detail_y - CARD_GAP - name_h;
    let avatar_y = name_y - CARD_GAP - AVATAR;
    if card.kids {
        // Feet where the avatar would end; the character is taller than it, so it is scaled
        // to fill the card above the avatar's spot.
        let feet = avatar_y + AVATAR;
        let scale = ((feet - rect.y - CHARACTER_TOP_GAP) / kids::TALLEST_WITH_CREST).min(0.85);
        kids::portrait(&card.name, cx, feet, scale, fill);
    } else {
        let area = Rect::new(
            cx - NOTES_W / 2.0,
            rect.y,
            NOTES_W,
            (avatar_y - CARD_GAP - rect.y).max(0.0),
        );
        notes(
            area,
            index,
            nickname_palette_index(&card.name),
            if selected { 1.0 } else { NOTE_DIM },
        );
        nickname_avatar(cx, avatar_y + AVATAR / 2.0, AVATAR, &card.name, None);
    }
    centered(&card.name, cx, name_y, text_w, TextStyle::H2, name_color);
    centered(
        &card.detail,
        cx,
        detail_y,
        text_w,
        TextStyle::Small,
        detail_color,
    );
    if card.last_used {
        let label = "Last used";
        let w = text_width(label, TextStyle::Caption) + 20.0;
        badge_label(cx - w / 2.0, chip_y, label);
    }
}

fn new_player_tile(rect: Rect, selected: bool, hover: f32) {
    let p = theme();
    if selected || hover > 0.0 {
        let fill = if selected {
            c(p.surface_hover)
        } else {
            with_alpha(c(p.surface), hover)
        };
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, CARD_RADIUS, fill);
    }
    paint_dashed_rect(rect, CARD_RADIUS, 2.0, c(p.border));
    let cx = rect.x + rect.w / 2.0;
    let text_w = rect.w - 2.0 * CARD_PAD_X;
    let name_h = TextStyle::H2.spec().line_height;
    let detail_h = TextStyle::Small.spec().line_height;
    let block = AVATAR + CARD_GAP + name_h + CARD_GAP + detail_h;
    let y = rect.y + (rect.h - block - CARD_PAD_BOTTOM) / 2.0;
    draw_circle(cx, y + AVATAR / 2.0, AVATAR / 2.0, c(p.surface_raised));
    draw_icon(Icon::Plus, cx, y + AVATAR / 2.0, PLUS, c(p.text));
    let name_y = y + AVATAR + CARD_GAP;
    centered("New player", cx, name_y, text_w, TextStyle::H2, c(p.text));
    centered(
        "Starts with setup",
        cx,
        name_y + name_h + CARD_GAP,
        text_w,
        TextStyle::Small,
        c(p.text_muted),
    );
}

#[cfg(test)]
mod tests {
    use neothesia_core::design::studio::{ThemeKind, with_text_scale};

    use super::super::data::tests::players;
    use super::*;
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::theme::{with_reduce_motion, with_theme};

    const NAMES: [&str; 7] = [
        "Default", "Alex", "Noa", "Sam", "Charlie", "Robin", "Camille",
    ];
    const LONG: &str = "Alex Noa Sam Charlie Robin Camille Alex ";

    struct Screen {
        state: PickerState,
        ui: PickerUi,
        width: f32,
    }

    impl Screen {
        fn new(names: &[&str], active: usize) -> Self {
            kit::reset();
            Self {
                state: PickerState::new(&players(names, active)),
                ui: PickerUi::default(),
                width: 1920.0,
            }
        }

        fn run(&mut self, input: FrameInput) -> Option<PickerChoice> {
            let mut out = None;
            frame(input, || {
                out = draw(&mut self.state, &mut self.ui, self.width)
            });
            out
        }

        fn key(&mut self, key: KeyCode) -> Option<PickerChoice> {
            self.run(keys(&[key]))
        }

        fn centre(&self, i: usize) -> (f32, f32) {
            let r = Geometry::new(&self.state, self.width).tile(&self.state, i, self.ui.offset);
            (r.x + r.w / 2.0, r.y + r.h / 2.0)
        }

        fn click(&mut self, x: f32, y: f32) -> Option<PickerChoice> {
            self.run(press(x, y));
            self.run(release(x, y))
        }
    }

    fn play(id: &str) -> Option<PickerChoice> {
        Some(PickerChoice::Play(id.into()))
    }

    #[test]
    fn enter_or_space_in_the_first_frame_plays_the_last_used_player() {
        for key in [KeyCode::Enter, KeyCode::Space] {
            let mut s = Screen::new(&NAMES[..3], 1);
            assert_eq!(s.key(key), play("p1"));
        }
    }

    #[test]
    fn arrows_and_tab_move_the_focus_with_the_selection() {
        with_reduce_motion(true, || {
            let mut s = Screen::new(&NAMES[..5], 1);
            s.run(FrameInput::default());
            assert!(focus::is_focused(tile_id(1)));
            s.key(KeyCode::Right);
            assert!(focus::is_focused(tile_id(2)));
            s.key(KeyCode::Left);
            // The short last row.
            s.key(KeyCode::Down);
            assert_eq!(s.state.selected, 4);
            assert!(focus::is_focused(tile_id(4)));
            s.key(KeyCode::Up);
            assert_eq!(s.state.selected, 1);
            s.key(KeyCode::Tab);
            s.run(FrameInput::default());
            assert_eq!(s.state.selected, 2);
            assert_eq!(s.key(KeyCode::Enter), play("p2"));
        });
    }

    #[test]
    fn a_click_plays_and_a_click_on_nothing_keeps_the_focus() {
        let mut s = Screen::new(&NAMES[..3], 1);
        s.run(FrameInput::default());
        let (x, y) = s.centre(2);
        assert_eq!(s.click(x, y), play("p2"));
        assert_eq!(s.click(10.0, 500.0), None);
        s.run(FrameInput::default());
        assert!(focus::is_focused(tile_id(2)));
    }

    #[test]
    fn the_new_player_form_owns_the_keys_and_creates_a_valid_name() {
        with_reduce_motion(true, || {
            let mut s = Screen::new(&NAMES[..2], 0);
            s.run(FrameInput::default());
            let (x, y) = s.centre(2);
            assert_eq!(s.click(x, y), None);
            assert!(s.ui.dialog.is_some());
            s.run(FrameInput::default());
            for key in [KeyCode::Left, KeyCode::Up, KeyCode::Down] {
                s.key(key);
            }
            assert_eq!(
                s.state.selected, 2,
                "the grid does not move behind the form"
            );
            // A click on a card behind it does nothing.
            let behind = s.centre(0);
            assert_ne!(s.click(behind.0, 390.0), play("p0"));
            if s.ui.dialog.is_none() {
                // The click outside closed the form; open it again.
                s.run(FrameInput::default());
                s.key(KeyCode::Enter);
            }
            s.run(FrameInput::default());
            assert_eq!(s.key(KeyCode::Enter), None, "an empty name is refused");
            assert!(s.ui.dialog.is_some());
            s.run(FrameInput {
                typed: "  Nova ".into(),
                ..FrameInput::default()
            });
            assert_eq!(
                s.key(KeyCode::Enter),
                Some(PickerChoice::Create {
                    name: "Nova".into(),
                    kids: false
                })
            );
            assert!(s.ui.dialog.is_none());
        });
    }

    #[test]
    fn escape_closes_the_form_and_the_tile_gets_the_focus_back() {
        with_reduce_motion(true, || {
            let mut s = Screen::new(&NAMES[..2], 0);
            s.run(FrameInput::default());
            s.key(KeyCode::Right);
            s.key(KeyCode::Right);
            assert_eq!(s.key(KeyCode::Enter), None);
            s.run(FrameInput::default());
            assert!(focus::is_focused(crate::ui::new_player::field_id()));
            assert_eq!(s.key(KeyCode::Escape), None);
            assert!(s.ui.dialog.is_none());
            s.run(FrameInput::default());
            assert!(focus::is_focused(tile_id(2)));
        });
    }

    #[test]
    fn the_keyboard_scrolls_to_a_third_row() {
        with_reduce_motion(true, || {
            let names = ["Alex"; 10];
            let mut s = Screen::new(&names, 0);
            s.run(FrameInput::default());
            s.key(KeyCode::Down);
            s.key(KeyCode::Down);
            s.run(FrameInput::default());
            s.run(FrameInput::default());
            let g = Geometry::new(&s.state, s.width);
            let tile = g.tile(&s.state, s.state.selected, s.ui.offset);
            assert!(s.ui.offset > 0.0);
            assert!(tile.y >= g.view.y && tile.bottom() <= g.view.bottom());
            // And a player already on the third row is shown from the start.
            let mut late = Screen::new(&names, 9);
            late.run(FrameInput::default());
            late.run(FrameInput::default());
            assert!(late.ui.offset > 0.0);
        });
    }

    #[test]
    fn long_names_stay_inside_their_cards() {
        assert_eq!(LONG.chars().count(), 40);
        for (n, width) in [(3, 1440.0), (7, 1440.0), (3, 1920.0), (7, 1920.0)] {
            for pct in [100, 130] {
                let names = vec![LONG; n];
                let mut s = Screen::new(&names, 0);
                s.state.cards[1].kids = true;
                s.state.cards[1].detail.clear();
                s.width = width;
                let texts = drawn_at_scale(pct, || {
                    draw(&mut s.state, &mut s.ui, width);
                });
                with_text_scale(pct, || {
                    let g = Geometry::new(&s.state, width);
                    let cards: Vec<(&str, Rect)> = (0..s.state.tiles())
                        .map(|i| ("card", g.tile(&s.state, i, 0.0)))
                        .collect();
                    for (_, r) in &cards {
                        assert!(r.x >= 0.0 && r.right() <= width);
                        assert!(
                            r.bottom() <= g.view.bottom(),
                            "{n} at {width} {pct}%: {r:?}"
                        );
                    }
                    assert_no_problems("picker", texts_crossing(&texts, &cards));
                });
                assert_no_problems("picker", texts_overlapping(&texts));
                assert_no_problems("picker", texts_cut(&texts, &[LONG]));
            }
        }
    }

    fn render_png(
        names: &[&str],
        kind: ThemeKind,
        width: f32,
        dialog: bool,
        child: Option<usize>,
    ) -> image::RgbaImage {
        use crate::gfx;
        kit::reset();
        // The mockups' levels; "Alex" is the last used one.
        let mut list = players(names, 1.min(names.len() - 1));
        for (card, level) in list.list.iter_mut().zip([3, 7, 12, 1, 5, 2, 9]) {
            card.level = Some(level);
        }
        if let Some(i) = child {
            list.list[i].kids = true;
        }
        let mut state = PickerState::new(&list);
        let mut ui = PickerUi::default();
        if dialog {
            ui.dialog = Some(NewPlayerDialog::new());
        }
        let image = with_theme(kind, || {
            with_reduce_motion(true, || {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(width, gfx::VIRTUAL_H))
                    .with_pixels_per_point(1.0)
                    .wgpu()
                    .build_ui(|egui_ui| {
                        let ctx = egui_ui.ctx().clone();
                        ctx.set_fonts(gfx::font_definitions());
                        gfx::begin_frame(&ctx);
                        gfx::set_virtual_camera(width);
                        kit::begin_frame_with(FrameInput::default());
                        draw(&mut state, &mut ui, width);
                        kit::end_frame();
                        gfx::end_frame();
                    });
                for _ in 0..4 {
                    harness.step();
                }
                harness.render().expect("offscreen render")
            })
        });
        kit::reset();
        image
    }

    /// `PROFILES_PNG_DIR=$PWD/design/studio-stage/profiles cargo test -p neothesia
    /// write_profile_picker_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_profile_picker_pngs() {
        let out = std::env::var_os("PROFILES_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set PROFILES_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let save = |name: &str, image: image::RgbaImage| image.save(out.join(name)).unwrap();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            let id = kind.id();
            save(
                &format!("picker-3-{id}.png"),
                render_png(&NAMES[..3], kind, 1920.0, false, None),
            );
            save(
                &format!("picker-7-{id}.png"),
                render_png(&NAMES, kind, 1920.0, false, None),
            );
        }
        let dark = ThemeKind::Dark;
        save(
            "picker-3-1440-dark.png",
            render_png(&NAMES[..3], dark, 1440.0, false, None),
        );
        save(
            "picker-7-1440-dark.png",
            render_png(&NAMES, dark, 1440.0, false, None),
        );
        with_text_scale(130, || {
            save(
                "picker-3-130-dark.png",
                render_png(&NAMES[..3], dark, 1920.0, false, None),
            );
            save(
                "picker-7-130-1440-dark.png",
                render_png(&NAMES, dark, 1440.0, false, None),
            );
        });
        save(
            "picker-new-player-dark.png",
            render_png(&NAMES[..3], dark, 1920.0, true, None),
        );
        // The third player is a child; then the same with them selected.
        for kind in [ThemeKind::Dark, ThemeKind::Light] {
            save(
                &format!("picker-child-{}.png", kind.id()),
                render_png(&NAMES[..3], kind, 1920.0, false, Some(2)),
            );
        }
        with_text_scale(130, || {
            save(
                "picker-7-child-130-1440-dark.png",
                render_png(&NAMES, dark, 1440.0, false, Some(1)),
            );
        });
        crate::ui::shell::switcher::tests::write_switcher_pngs(&out);
    }
}
