//! The sidebar's player switcher: a popover listing the players, and the New player form.
//! Both are drawn over the page, after it.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::ShellLayout;
use crate::gfx::{
    KeyCode, draw_line, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow,
    draw_styled, draw_styled_ellipsized, text_width,
};
use crate::profiles::{PlayerCard, Players};
use crate::ui::kit::button::{ButtonKind, ButtonProps, button, with_alpha};
use crate::ui::kit::containers::{scroll_area_on, scroll_start_at, scroll_to};
use crate::ui::kit::display::{nickname_avatar, popover_shadow};
use crate::ui::kit::focus;
use crate::ui::kit::input;
use crate::ui::kit::{Layer, WidgetId, interact, modal_rect, paint_focus_ring, with_layer};
use crate::ui::layout::Rect;
use crate::ui::new_player::{NewPlayerAction, NewPlayerDialog};
use crate::ui::theme::{c, theme};

const WIDTH: f32 = 400.0;
const PAD: f32 = 12.0;
/// How far the popover reaches back over the sidebar.
const OVERLAP: f32 = 12.0;
/// Room kept below and above it on the canvas.
const MARGIN: f32 = 28.0;
const TITLE_PAD_TOP: f32 = 10.0;
const TITLE_PAD_BOTTOM: f32 = 8.0;
const TITLE_PAD_X: f32 = 14.0;
const ROW_H: f32 = 68.0;
const ROW_GAP: f32 = 4.0;
const ROW_PAD: f32 = 14.0;
const AVATAR: f32 = 44.0;
const SEPARATOR_H: f32 = 17.0;
const BUTTON_H: f32 = 48.0;
const BUTTON_GAP: f32 = 8.0;
/// Room in the list for the focus rings of its rows.
const RING_ROOM: f32 = 4.0;
const PLAYING: &str = "Playing now";

/// The keys the page must not see while the switcher or its form is up.
pub const OWNED_KEYS: [KeyCode; 12] = [
    KeyCode::Escape,
    KeyCode::Enter,
    KeyCode::Space,
    KeyCode::Up,
    KeyCode::Down,
    KeyCode::Left,
    KeyCode::Right,
    KeyCode::Delete,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::PageUp,
    KeyCode::PageDown,
];

/// What the player asked for.
#[derive(Debug, PartialEq, Eq)]
pub enum SwitcherAction {
    Switch(String),
    Create {
        name: String,
        kids: bool,
    },
    /// Open Settings on Local profiles.
    Manage,
}

#[derive(Default)]
struct Popover {
    /// The row or button the keyboard is on: the players, then New player, then Manage.
    cursor: usize,
    offset: f32,
    /// Not drawn yet.
    fresh: bool,
}

/// The switcher's state. Reset it when the page changes.
#[derive(Default)]
pub struct Switcher {
    popover: Option<Popover>,
    dialog: Option<NewPlayerDialog>,
}

pub(crate) fn row_id(i: usize) -> WidgetId {
    WidgetId::new("switcher").with("row").with(i)
}

pub(crate) fn new_id() -> WidgetId {
    WidgetId::new("switcher").with("new")
}

pub(crate) fn manage_id() -> WidgetId {
    WidgetId::new("switcher").with("manage")
}

fn scroll_id() -> WidgetId {
    WidgetId::new("switcher").with("list")
}

/// Where the keyboard goes from `at` among `rows` players followed by the two buttons.
pub fn moved(at: usize, rows: usize, key: KeyCode) -> usize {
    let (new, manage) = (rows, rows + 1);
    match key {
        KeyCode::Up if at >= new => rows.saturating_sub(1),
        KeyCode::Up => at.saturating_sub(1),
        KeyCode::Down if at >= new => at,
        KeyCode::Down => at + 1,
        KeyCode::Left if at == manage => new,
        KeyCode::Right if at == new => manage,
        _ => at,
    }
}

fn title_h() -> f32 {
    TITLE_PAD_TOP + TextStyle::H3.spec().line_height + TITLE_PAD_BOTTOM
}

fn row_h() -> f32 {
    let text = TextStyle::BodyStrong.spec().line_height + TextStyle::Caption.spec().line_height;
    ROW_H.max(text + space::S8)
}

/// Where the popover goes: beside the sidebar, at the bottom of the canvas, the list capped
/// to what fits.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Geometry {
    pub panel: Rect,
    pub list: Rect,
    content_h: f32,
}

impl Geometry {
    pub(crate) fn new(layout: &ShellLayout, players: usize) -> Self {
        let n = players as f32;
        let content_h = n * row_h() + (n - 1.0).max(0.0) * ROW_GAP + 2.0 * RING_ROOM;
        let fixed = 2.0 * PAD + title_h() + SEPARATOR_H + BUTTON_H;
        let list_h = content_h.min(layout.sidebar.h - 2.0 * MARGIN - fixed);
        let h = fixed + list_h;
        let panel = Rect::new(
            layout.sidebar.right() - OVERLAP,
            layout.sidebar.bottom() - MARGIN - h,
            WIDTH,
            h,
        );
        let list = Rect::new(
            panel.x + PAD - RING_ROOM,
            panel.y + PAD + title_h(),
            panel.w - 2.0 * (PAD - RING_ROOM),
            list_h,
        );
        Self {
            panel,
            list,
            content_h,
        }
    }

    /// Row `i` with the list scrolled by `offset`.
    pub(crate) fn row(&self, i: usize, offset: f32) -> Rect {
        Rect::new(
            self.panel.x + PAD,
            self.list.y + RING_ROOM + i as f32 * (row_h() + ROW_GAP) - offset,
            self.panel.w - 2.0 * PAD,
            row_h(),
        )
    }

    /// The New player and Manage buttons.
    pub(crate) fn buttons(&self) -> [Rect; 2] {
        let w = (self.panel.w - 2.0 * PAD - BUTTON_GAP) / 2.0;
        let y = self.panel.bottom() - PAD - BUTTON_H;
        [0.0, 1.0].map(|i| Rect::new(self.panel.x + PAD + i * (w + BUTTON_GAP), y, w, BUTTON_H))
    }
}

impl Switcher {
    /// The popover or the form is up: the page must not get [`OWNED_KEYS`].
    pub fn is_open(&self) -> bool {
        self.popover.is_some() || self.dialog.is_some()
    }

    #[cfg(test)]
    pub(crate) fn popover_is_open(&self) -> bool {
        self.popover.is_some()
    }

    #[cfg(test)]
    pub(crate) fn dialog_is_open(&self) -> bool {
        self.dialog.is_some()
    }

    /// The sidebar's switch button: open the popover on the player who plays.
    pub fn open(&mut self, players: &Players) {
        let cursor = players
            .list
            .iter()
            .position(|p| p.id == players.active)
            .unwrap_or(0);
        self.dialog = None;
        self.popover = Some(Popover {
            cursor,
            offset: 0.0,
            fresh: true,
        });
    }

    #[cfg(test)]
    pub(crate) fn open_new_player(&mut self) {
        self.popover = None;
        self.dialog = Some(NewPlayerDialog::new());
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// Draw whatever is up. `opener` is the switch button, which gets the focus back when the
    /// popover closes on Escape. Call inside the kit frame, after the page.
    pub fn draw(
        &mut self,
        layout: &ShellLayout,
        players: &Players,
        opener: WidgetId,
    ) -> Option<SwitcherAction> {
        if !self.is_open() {
            return None;
        }
        // A take started: the sidebar is locked, and so is this.
        if super::nav_locked() {
            self.close();
            return None;
        }
        // No shortcut read by the page acts behind this.
        focus::note_text_active();
        if let Some(dialog) = self.dialog.as_mut() {
            return match dialog.draw() {
                Some(NewPlayerAction::Create { name, kids }) => {
                    self.dialog = None;
                    Some(SwitcherAction::Create { name, kids })
                }
                Some(NewPlayerAction::Cancel) => {
                    self.dialog = None;
                    focus::focus(opener);
                    None
                }
                None => None,
            };
        }
        let popover = self.popover.as_mut()?;
        let g = Geometry::new(layout, players.list.len());
        let chosen = with_layer(Layer::Overlay, || draw_popover(popover, &g, players));
        match chosen {
            Some(Chosen::Row(i)) => {
                self.close();
                let id = &players.list.get(i)?.id;
                // The player who plays: only close.
                if *id == players.active {
                    focus::focus(opener);
                    return None;
                }
                Some(SwitcherAction::Switch(id.clone()))
            }
            Some(Chosen::New) => {
                self.popover = None;
                self.dialog = Some(NewPlayerDialog::new());
                None
            }
            Some(Chosen::Manage) => {
                self.close();
                Some(SwitcherAction::Manage)
            }
            Some(Chosen::Dismiss { by_key }) => {
                self.close();
                if by_key {
                    focus::focus(opener);
                }
                None
            }
            None => None,
        }
    }
}

enum Chosen {
    Row(usize),
    New,
    Manage,
    Dismiss { by_key: bool },
}

fn draw_popover(popover: &mut Popover, g: &Geometry, players: &Players) -> Option<Chosen> {
    let fresh = std::mem::replace(&mut popover.fresh, false);
    let rows = players.list.len();
    let id_of = |i: usize| match i.checked_sub(rows) {
        None => row_id(i),
        Some(0) => new_id(),
        Some(_) => manage_id(),
    };

    // The page behind gets neither the pointer nor the focus.
    let (vw, vh) = crate::gfx::virtual_size();
    modal_rect(Rect::new(0.0, 0.0, vw, vh));

    // Keep the cursor and the focus together; Up and Down are the list's own.
    let focused = (0..rows + 2).find(|&i| focus::is_focused(id_of(i)));
    let mut cursor = focused.unwrap_or(popover.cursor).min(rows + 1);
    let mut stepped = false;
    for key in [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
        if focus::consume(key) {
            cursor = moved(cursor, rows, key);
            stepped = true;
        }
    }
    let changed = cursor != popover.cursor && focus::keyboard_mode();
    popover.cursor = cursor;
    if stepped || focused.is_none() {
        focus::focus(id_of(cursor));
    }
    if (fresh || stepped || changed) && cursor < rows {
        let top = g.row(cursor, 0.0).y - g.list.y;
        let offset = crate::scene::profile_picker::data::show_row(
            popover.offset,
            top,
            row_h(),
            g.list.h,
            RING_ROOM,
        );
        if fresh {
            scroll_start_at(scroll_id(), offset);
        } else {
            scroll_to(scroll_id(), offset);
        }
    }

    paint_panel(g);
    let mut chosen = None;
    let p = theme();
    let scroll = scroll_area_on(scroll_id(), g.list, g.content_h, p.surface, |content| {
        let offset = g.list.y - content.y;
        for (i, player) in players.list.iter().enumerate() {
            let rect = g.row(i, offset);
            let res = interact(row_id(i), rect, true, true);
            player_row(rect, player, player.id == players.active, res.visual.hover);
            if res.visual.focused {
                paint_focus_ring(rect, radius::CONTROL, c(theme().surface));
            }
            if res.clicked {
                chosen = Some(Chosen::Row(i));
            }
        }
    });
    popover.offset = scroll.offset;

    let y = g.list.bottom() + SEPARATOR_H / 2.0;
    draw_line(
        g.panel.x + PAD,
        y,
        g.panel.right() - PAD,
        y,
        1.0,
        c(p.border),
    );
    let [new, manage] = g.buttons();
    let props = |label| ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        ..ButtonProps::default()
    };
    if button(new_id(), new, &props("New player")).clicked {
        chosen = Some(Chosen::New);
    }
    if button(manage_id(), manage, &props("Manage")).clicked {
        chosen = Some(Chosen::Manage);
    }

    if chosen.is_none() {
        let ptr = input::input();
        if focus::consume(KeyCode::Escape) {
            chosen = Some(Chosen::Dismiss { by_key: true });
        } else if !fresh && ptr.primary_pressed && !g.panel.contains(ptr.pointer.0, ptr.pointer.1) {
            chosen = Some(Chosen::Dismiss { by_key: false });
        }
    }
    chosen
}

fn paint_panel(g: &Geometry) {
    let p = theme();
    let r = g.panel;
    draw_shadow(r.x, r.y, r.w, r.h, radius::CARD, popover_shadow());
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(p.surface));
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD, 1.0, c(p.border));
    draw_styled(
        "Switch player",
        r.x + PAD + TITLE_PAD_X,
        r.y + PAD + TITLE_PAD_TOP,
        TextStyle::H3,
        c(p.text),
    );
}

fn player_row(rect: Rect, player: &PlayerCard, playing: bool, hover: f32) {
    let p = theme();
    if hover > 0.0 {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            with_alpha(c(p.surface_raised), hover),
        );
    }
    let cy = rect.y + rect.h / 2.0;
    nickname_avatar(
        rect.x + ROW_PAD + AVATAR / 2.0,
        cy,
        AVATAR,
        &player.name,
        None,
    );
    let x = rect.x + ROW_PAD + AVATAR + ROW_PAD;
    let mut right = rect.right() - ROW_PAD;
    if playing {
        let w = text_width(PLAYING, TextStyle::Caption);
        right -= w;
        draw_styled(
            PLAYING,
            right,
            cy - TextStyle::Caption.spec().line_height / 2.0,
            TextStyle::Caption,
            c(p.success),
        );
        right -= ROW_PAD;
    }
    let name_h = TextStyle::BodyStrong.spec().line_height;
    let level_h = TextStyle::Caption.spec().line_height;
    let top = cy - (name_h + level_h) / 2.0;
    draw_styled_ellipsized(
        &player.name,
        x,
        top,
        right - x,
        TextStyle::BodyStrong,
        c(p.text),
    );
    // A child has no level to show.
    let level = match player.level {
        _ if player.kids => "Kids mode".into(),
        Some(level) => format!("Level {level}"),
        None => "New".into(),
    };
    draw_styled(&level, x, top + name_h, TextStyle::Caption, c(p.text_muted));
}

#[cfg(test)]
pub(crate) mod tests {
    use neothesia_core::design::studio::{ThemeKind, with_text_scale};

    use super::super::{DeviceStatus, SidebarItem, shell_layout, sidebar, switch_id};
    use super::*;
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::theme::{with_reduce_motion, with_theme};

    const LONG: &str = "Alex Noa Sam Charlie Robin Camille Alex ";
    const PAGE_BUTTON: Rect = Rect::new(900.0, 900.0, 200.0, 48.0);

    fn players(names: &[&str], active: usize) -> Players {
        Players {
            list: names
                .iter()
                .enumerate()
                .map(|(i, n)| PlayerCard {
                    id: format!("p{i}"),
                    name: n.to_string(),
                    level: Some([3, 7, 12][i % 3]),
                    kids: false,
                })
                .collect(),
            active: format!("p{active}"),
        }
    }

    fn three() -> Players {
        players(&["Default", "Alex", "Noa"], 1)
    }

    /// One frame as the app draws it: a page button that reads Enter and Escape, then the
    /// switcher. Returns (the page saw a key or a click, what the switcher asked for).
    fn run(s: &mut Switcher, p: &Players, input: FrameInput) -> (bool, Option<SwitcherAction>) {
        let layout = shell_layout(1920.0);
        let (mut page, mut action) = (false, None);
        frame(input, || {
            let held = s.is_open().then(|| focus::hold_keys(&OWNED_KEYS));
            page |= interact(WidgetId::new("page"), PAGE_BUTTON, true, true).clicked;
            page |= focus::consume(KeyCode::Escape) || focus::consume(KeyCode::Enter);
            if let Some(held) = held {
                focus::release_keys(&held);
            }
            action = s.draw(&layout, p, switch_id());
        });
        (page, action)
    }

    fn opened(p: &Players) -> Switcher {
        kit::reset();
        let mut s = Switcher::default();
        s.open(p);
        run(&mut s, p, FrameInput::default());
        run(&mut s, p, FrameInput::default());
        s
    }

    #[test]
    fn the_cursor_walks_the_rows_then_the_two_buttons() {
        use KeyCode::{Down, Left, Right, Up};
        assert_eq!(moved(0, 3, Up), 0);
        assert_eq!(moved(2, 3, Down), 3);
        assert_eq!(moved(3, 3, Down), 3);
        assert_eq!(moved(3, 3, Right), 4);
        assert_eq!(moved(4, 3, Left), 3);
        assert_eq!(moved(4, 3, Up), 2);
        assert_eq!(moved(1, 3, Left), 1);
    }

    #[test]
    fn the_player_who_plays_only_closes_and_another_switches() {
        with_reduce_motion(true, || {
            let p = three();
            let mut s = opened(&p);
            assert!(focus::is_focused(row_id(1)));
            let (page, action) = run(&mut s, &p, keys(&[KeyCode::Enter]));
            assert!(!page && action.is_none() && !s.is_open());

            let mut s = opened(&p);
            run(&mut s, &p, keys(&[KeyCode::Down]));
            let (page, action) = run(&mut s, &p, keys(&[KeyCode::Enter]));
            assert!(!page, "the page does not see the key");
            assert_eq!(action, Some(SwitcherAction::Switch("p2".into())));
            assert!(!s.is_open());
        });
    }

    #[test]
    fn the_buttons_are_reachable_by_keyboard() {
        with_reduce_motion(true, || {
            let p = three();
            let mut s = opened(&p);
            for key in [KeyCode::Down, KeyCode::Down, KeyCode::Right] {
                run(&mut s, &p, keys(&[key]));
            }
            assert!(focus::is_focused(manage_id()));
            let (_, action) = run(&mut s, &p, keys(&[KeyCode::Enter]));
            assert_eq!(action, Some(SwitcherAction::Manage));

            let mut s = opened(&p);
            run(&mut s, &p, keys(&[KeyCode::Down]));
            run(&mut s, &p, keys(&[KeyCode::Down]));
            assert!(focus::is_focused(new_id()));
            let (_, action) = run(&mut s, &p, keys(&[KeyCode::Enter]));
            assert!(action.is_none() && s.dialog_is_open() && !s.popover_is_open());
            run(&mut s, &p, FrameInput::default());
            run(
                &mut s,
                &p,
                FrameInput {
                    typed: "Nova".into(),
                    ..FrameInput::default()
                },
            );
            let (page, action) = run(&mut s, &p, keys(&[KeyCode::Enter]));
            assert!(!page);
            assert_eq!(
                action,
                Some(SwitcherAction::Create {
                    name: "Nova".into(),
                    kids: false
                })
            );
            assert!(!s.is_open());
        });
    }

    #[test]
    fn escape_and_a_click_outside_close_without_reaching_the_page() {
        with_reduce_motion(true, || {
            let p = three();
            let mut s = opened(&p);
            let (page, action) = run(&mut s, &p, keys(&[KeyCode::Escape]));
            assert!(!page && action.is_none() && !s.is_open());
            assert!(focus::is_focused(switch_id()) || focus::focused().is_none());

            let mut s = opened(&p);
            let (x, y) = (PAGE_BUTTON.x + 10.0, PAGE_BUTTON.y + 10.0);
            let (page, _) = run(&mut s, &p, press(x, y));
            assert!(!page && !s.is_open());
            let (page, _) = run(&mut s, &p, release(x, y));
            assert!(!page);

            let mut s = Switcher::default();
            s.open_new_player();
            run(&mut s, &p, FrameInput::default());
            let (page, _) = run(&mut s, &p, keys(&[KeyCode::Escape]));
            assert!(!page && !s.is_open());
        });
    }

    #[test]
    fn a_row_click_switches_and_a_locked_nav_closes() {
        with_reduce_motion(true, || {
            let p = three();
            let mut s = opened(&p);
            let r = Geometry::new(&shell_layout(1920.0), 3).row(0, 0.0);
            run(&mut s, &p, press(r.x + 20.0, r.y + 20.0));
            let (_, action) = run(&mut s, &p, release(r.x + 20.0, r.y + 20.0));
            assert_eq!(action, Some(SwitcherAction::Switch("p0".into())));

            let mut s = opened(&p);
            super::super::set_nav_locked(true);
            run(&mut s, &p, FrameInput::default());
            super::super::set_nav_locked(false);
            assert!(!s.is_open());
        });
    }

    #[test]
    fn many_long_names_stay_on_screen_and_the_cursor_stays_visible() {
        with_reduce_motion(true, || {
            let names = [LONG; 30];
            let p = players(&names, 29);
            for width in [1440.0, 1920.0] {
                for pct in [100, 130] {
                    let layout = shell_layout(width);
                    with_text_scale(pct, || {
                        let g = Geometry::new(&layout, names.len());
                        assert!(g.panel.y >= 0.0 && g.panel.bottom() <= 1080.0);
                        assert!(g.panel.x >= 0.0 && g.panel.right() <= width);
                    });
                    let mut s = opened(&p);
                    let texts = drawn_at_scale(pct, || {
                        s.open(&p);
                        s.draw(&layout, &p, switch_id());
                        assert!(focus::is_focused(row_id(29)));
                    });
                    assert_no_problems("switcher", texts_overlapping_visible(&texts));
                    assert_no_problems("switcher", texts_cut(&texts, &[LONG]));
                    with_text_scale(pct, || {
                        let g = Geometry::new(&layout, names.len());
                        assert_no_problems(
                            "switcher",
                            texts_crossing(&texts, &[("panel sides", sides(g.panel))]),
                        );
                    });
                }
            }
            let mut s = opened(&p);
            run(&mut s, &p, FrameInput::default());
            let offset = s.popover.as_ref().unwrap().offset;
            let g = Geometry::new(&shell_layout(1920.0), names.len());
            let row = g.row(29, offset);
            assert!(
                row.y >= g.list.y && row.bottom() <= g.list.bottom(),
                "{row:?}"
            );
        });
    }

    /// The panel's sides only: rows scrolled out of the list are clipped, not moved.
    fn sides(panel: Rect) -> Rect {
        Rect::new(panel.x, -10_000.0, panel.w, 20_000.0)
    }

    fn texts_overlapping_visible(texts: &[crate::gfx::record::Drawn]) -> Vec<String> {
        // Rows scrolled out of the list share its place with the title: skip the off-canvas.
        let visible: Vec<_> = texts
            .iter()
            .filter(|t| t.y >= 0.0 && t.text.ends_with('\u{2026}'))
            .cloned()
            .collect();
        texts_overlapping(&visible)
    }

    fn render_png(kind: ThemeKind, width: f32, p: &Players) -> image::RgbaImage {
        use crate::gfx;
        use crate::ui::kit::display::paint_card;
        kit::reset();
        let layout = shell_layout(width);
        let device = DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
        let mut s = Switcher::default();
        s.open(p);
        // The pointer rests on the last row, as in the mockup.
        let hovered = Geometry::new(&layout, p.list.len()).row(p.list.len().min(3) - 1, 0.0);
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
                        kit::begin_frame_with(at(hovered.right() - 40.0, hovered.y + 20.0));
                        let bg: gfx::Color = theme().bg.into();
                        gfx::draw_rectangle(0.0, 0.0, width, gfx::VIRTUAL_H, bg);
                        let page = layout.content.inset(56.0);
                        draw_styled(
                            "Good evening",
                            page.x,
                            page.y,
                            TextStyle::H1,
                            c(theme().text),
                        );
                        paint_card(Rect::new(page.x, page.y + 100.0, page.w, 420.0), true);
                        paint_card(Rect::new(page.x, page.y + 550.0, page.w, 440.0), true);
                        sidebar(&layout, SidebarItem::Home, &device, p);
                        s.draw(&layout, p, switch_id());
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

    pub(crate) fn write_switcher_pngs(out: &std::path::Path) {
        let save = |name: &str, image: image::RgbaImage| image.save(out.join(name)).unwrap();
        let p = three();
        for kind in [ThemeKind::Dark, ThemeKind::Light] {
            save(
                &format!("switcher-{}.png", kind.id()),
                render_png(kind, 1920.0, &p),
            );
        }
        let dark = ThemeKind::Dark;
        let mut with_child = three();
        with_child.list[2].kids = true;
        save(
            "switcher-child-dark.png",
            render_png(dark, 1920.0, &with_child),
        );
        save("switcher-rail-dark.png", render_png(dark, 1440.0, &p));
        let mut many = vec![
            "Default", "Alex", "Noa", "Sam", "Charlie", "Robin", "Camille",
        ];
        many.extend(["Alex", "Noa", "Sam", "Charlie", "Robin", "Camille", "Alex"]);
        many[1] = LONG;
        with_text_scale(130, || {
            save(
                "switcher-many-130-rail-dark.png",
                render_png(dark, 1440.0, &players(&many, 1)),
            );
        });
    }
}
