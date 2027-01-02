//! Home's painting and widgets. Pure of `Context`: it reads a [`HomeData`] and returns the
//! action the player chose, so tests can drive it without the app.

use std::path::PathBuf;

use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, radius, space};

use super::data::{Hero, HomeData, RecentRow, RowState, TodayCard, TodayRow, WeekCard};
use crate::gfx::{
    Color, draw_circle, draw_circle_lines, draw_line, draw_rectangle, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_rounded_rectangle_lines, draw_shadow, draw_styled,
    draw_styled_ellipsized, ellipsize, pop_clip, push_clip, text_width,
};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, lerp, with_alpha,
};
use crate::ui::kit::display::{
    ChipTone, Leading, ListRowProps, ROW_H, card_shadow, empty_state, list_row, paint_card,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::images::cover_seed;
use crate::ui::kit::interact::{interact, paint_focus_ring, pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::media::{MediaCardProps, media_card, media_card_height};
use crate::ui::kit::progress::{bar_chart_week, progress_bar};
use crate::ui::kit::text_input::{TextInput, search_field};
use crate::ui::kit::{WidgetId, focus, input};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};
use neothesia_core::design::studio::ThemeKind;

const HEADER_H: f32 = 68.0;
const PAGE_GAP: f32 = 32.0;
const HERO_H: f32 = 420.0;
const ROW_GAP: f32 = 12.0;
const TODAY_ROW_H: f32 = 56.0;
const BUTTON_H: f32 = 48.0;
const SEARCH_W: f32 = 380.0;
const SEARCH_W_RAIL: f32 = 300.0;
const SEARCH_PLACEHOLDER: &str = "Search songs, lessons\u{2026}";
const KEYS_H: f32 = 72.0;
const KEYS_H_RAIL: f32 = 64.0;

/// What the player chose on Home.
#[derive(Clone, Debug, PartialEq)]
pub enum HomeAction {
    /// The button of an empty library.
    AddSongs,
    Resume {
        path: PathBuf,
        position_secs: f32,
        hand: Option<String>,
        mode: Option<String>,
    },
    /// Open the song's details page.
    OpenSong(PathBuf),
    /// Open the Library, with a search typed on Home.
    OpenLibrary(Option<String>),
    FreePlay,
    /// Play today's lessons, in order.
    StartPractice(Vec<(String, String)>),
    ShowCourses,
}

/// State the page keeps between frames.
pub struct HomeUi {
    pub search: TextInput,
}

impl HomeUi {
    pub fn new() -> Self {
        Self {
            search: TextInput::new(80, SEARCH_PLACEHOLDER),
        }
    }
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("home").with(name)
}

fn btn(label: &str, kind: ButtonKind, size: ButtonSize, icon: Option<Icon>) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size,
        icon,
        ..ButtonProps::default()
    }
}

/// The header row: the date line over the greeting, or taller when the text is larger.
fn header_h() -> f32 {
    HEADER_H.max(TextStyle::Small.spec().line_height + TextStyle::H1.spec().line_height)
}

/// The hero and the three cards below it.
fn page_rects(content: Rect, hero_h: f32) -> (Rect, Vec<Rect>) {
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let top = content.y + space::PAGE_TOP;
    let hero = Rect::new(x, top + header_h() + PAGE_GAP, w, hero_h);
    let cards_y = hero.bottom() + PAGE_GAP;
    let cards = Rect::new(
        x,
        cards_y,
        w,
        (content.bottom() - space::PAGE_TOP - cards_y).max(0.0),
    );
    (hero, cards.columns(&[1.1, 0.9, 1.0], space::CARD_GAP))
}

/// The hero's height: 420, or taller when its text needs more room at the current text size.
/// When Today's practice cannot show all its rows below, the hero gives up height down to what its
/// text needs.
fn hero_height(data: &HomeData, content: Rect, rail: bool) -> f32 {
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    // `need` keeps the hero's padding; `least` is what its text needs with the padding squeezed.
    let (need, least) = match &data.hero {
        Hero::Continue { title, .. } => {
            let (style, lines) = continue_title(title, continue_text_w(w, rail));
            let content = continue_end(lines.len(), style) - CONTINUE_TOP;
            (
                content + 2.0 * CONTINUE_TOP,
                content + 2.0 * CONTINUE_PAD_LEAST,
            )
        }
        Hero::PickFirst(songs) => {
            let need = pick_layout(songs.len(), data.first_visit, w, rail).block + 2.0 * space::S16;
            (need, need)
        }
        Hero::Empty => (HERO_H, HERO_H),
    };
    let nominal = HERO_H.max(need);
    let today = page_rects(content, nominal).1[0];
    let short = today_card_height(&data.today, today.w) - today.h;
    if short > 0.0 {
        (nominal - short).max(least)
    } else {
        nominal
    }
}

/// Draw Home inside `content` and return the player's choice, if any.
pub fn draw(data: &HomeData, ui: &mut HomeUi, content: Rect, rail: bool) -> Option<HomeAction> {
    // Nothing outside the content area gets the pointer (the sidebar owns its own).
    push_pointer_clip(content);
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let top = content.y + space::PAGE_TOP;
    let mut action = header(data, ui, Rect::new(x, top, w, header_h()), rail);
    let (hero, cols) = page_rects(content, hero_height(data, content, rail));
    action = hero_section(data, hero, rail).or(action);
    action = today_card(&data.today, cols[0], rail).or(action);
    week_card(&data.week, cols[1], rail);
    action = recent_card(&data.recent, cols[2]).or(action);
    pop_pointer_clip();
    action
}

// ---------------------------------------------------------------- header

fn header(data: &HomeData, ui: &mut HomeUi, row: Rect, rail: bool) -> Option<HomeAction> {
    let p = theme();
    let mut action = None;

    let free = "Free play";
    let free_w = button_width(&btn(free, ButtonKind::Secondary, ButtonSize::Medium, None));
    let free_rect = Rect::new(
        row.right() - free_w,
        row.y + (row.h - BUTTON_H) / 2.0,
        free_w,
        BUTTON_H,
    );
    let search_w = (if rail { SEARCH_W_RAIL } else { SEARCH_W }).max(
        crate::ui::kit::text_input::search_field_width(SEARCH_PLACEHOLDER),
    );
    let search_rect = Rect::new(
        free_rect.x - space::S16 - search_w,
        row.y + (row.h - BUTTON_H) / 2.0,
        search_w,
        BUTTON_H,
    );
    let search_id = id("search");
    if search_field(search_id, search_rect, &mut ui.search, true).clicked {
        let q = ui.search.text.trim();
        action = Some(HomeAction::OpenLibrary(
            (!q.is_empty()).then(|| q.to_string()),
        ));
    }
    // "/" focuses the search; the frame it is typed in has already passed the field by.
    if focus::focused().is_none() && input::input().typed.contains('/') {
        focus::focus(search_id);
    }

    if button(
        id("free"),
        free_rect,
        &btn(free, ButtonKind::Secondary, ButtonSize::Medium, None),
    )
    .clicked
    {
        action = Some(HomeAction::FreePlay);
    }

    let mut right = search_rect.x;
    if data.streak_days > 0 {
        let label = if rail {
            format!("{} days", data.streak_days)
        } else {
            format!("{}-day streak", data.streak_days)
        };
        let pill_w = 2.0 * 18.0 + 20.0 + 10.0 + text_width(&label, TextStyle::Small);
        let pill = Rect::new(
            search_rect.x - space::S16 - pill_w,
            row.y + (row.h - 44.0) / 2.0,
            pill_w,
            44.0,
        );
        draw_rounded_rectangle(pill.x, pill.y, pill.w, pill.h, radius::FULL, c(p.surface));
        if theme_kind() == ThemeKind::HighContrast {
            draw_rounded_rectangle_lines(
                pill.x,
                pill.y,
                pill.w,
                pill.h,
                radius::FULL,
                1.0,
                c(p.accent_text),
            );
        }
        draw_icon(
            Icon::Star,
            pill.x + 18.0 + 10.0,
            pill.y + pill.h / 2.0,
            20.0,
            c(p.accent_text),
        );
        draw_styled(
            &label,
            pill.x + 18.0 + 30.0,
            pill.y + (pill.h - 24.0) / 2.0,
            TextStyle::Small,
            c(p.accent_text),
        );
        right = pill.x;
    }

    let text_w = (right - space::S16 - row.x).max(0.0);
    draw_styled_ellipsized(
        &data.date_label,
        row.x,
        row.y,
        text_w,
        TextStyle::Small,
        c(p.text_muted),
    );
    draw_styled_ellipsized(
        data.greeting.text(),
        row.x,
        row.y + TextStyle::Small.spec().line_height,
        text_w,
        TextStyle::H1,
        c(p.text),
    );
    action
}

// ---------------------------------------------------------------- hero

fn hero_section(data: &HomeData, hero: Rect, rail: bool) -> Option<HomeAction> {
    let p = theme();
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(hero.x, hero.y, hero.w, hero.h, radius::HERO, s);
    }
    draw_rounded_rectangle(hero.x, hero.y, hero.w, hero.h, radius::HERO, c(p.surface));
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            hero.x,
            hero.y,
            hero.w,
            hero.h,
            radius::HERO,
            1.0,
            c(p.border),
        );
    }
    match &data.hero {
        Hero::Continue { .. } => continue_hero(&data.hero, hero, rail),
        Hero::PickFirst(songs) => pick_hero(songs, data.first_visit, hero, rail),
        Hero::Empty => {
            let r = empty_state(
                id("hero-empty"),
                hero.inset(space::S24),
                Icon::Music,
                "Your library is empty",
                crate::wording::words().home_empty_body,
                Some(crate::wording::words().home_empty_button),
                None,
            );
            r.primary.then_some(HomeAction::AddSongs)
        }
    }
}

/// One falling-note lane of the hero art.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtLane {
    pub top: f32,
    pub h: f32,
    /// Index 0..4 into the note palette.
    pub color: usize,
    pub lit: bool,
}

fn hash(seed: &str) -> u64 {
    seed.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The lanes of the hero art for `seed`: the same every time, four of every fourteen lit.
pub fn hero_art(seed: &str, lanes: usize) -> Vec<ArtLane> {
    let base = cover_seed(seed).0;
    let h = hash(seed);
    let (a, b, k) = (
        (h % 97) as usize,
        ((h / 97) % 53) as usize,
        (h % 14) as usize,
    );
    (0..lanes)
        .map(|i| ArtLane {
            top: 24.0 + ((i * 71 + a) % 200) as f32,
            h: 48.0 + ((i * 49 + b) % 80) as f32,
            color: (i + base) % 4,
            lit: (i * 5 + k) % 14 < 4,
        })
        .collect()
}

fn paint_hero_art(seed: &str, hero: Rect, rail: bool) {
    let p = theme();
    let (art_w, pad, gap, key_gap, keys_h) = if rail {
        (540.0_f32.min(hero.w * 0.44), 36.0, 6.0, 3.0, KEYS_H_RAIL)
    } else {
        (760.0_f32.min(hero.w * 0.5), 44.0, 8.0, 3.0, KEYS_H)
    };
    let n = if rail { 12 } else { 14 };
    let art = Rect::new(hero.right() - art_w, hero.y, art_w, hero.h);
    let lanes_area = Rect::new(art.x + pad, art.y, art.w - 2.0 * pad, art.h - keys_h);
    let lane_w = (lanes_area.w - gap * (n as f32 - 1.0)) / n as f32;
    let dim = if theme_kind() == ThemeKind::HighContrast {
        0.6
    } else {
        0.5
    };
    push_clip(hero.x, hero.y, hero.w, hero.h);
    push_clip(lanes_area.x, lanes_area.y, lanes_area.w, lanes_area.h);
    let lanes = hero_art(seed, n);
    for (i, l) in lanes.iter().enumerate() {
        let col: Color = NOTE_PALETTE[l.color].into();
        let a = if l.lit { 1.0 } else { dim };
        let lx = lanes_area.x + i as f32 * (lane_w + gap);
        draw_rounded_rectangle(
            lx,
            lanes_area.y + l.top,
            lane_w,
            l.h,
            7.0,
            with_alpha(col, a),
        );
    }
    pop_clip();
    let keys_w = lanes_area.w;
    let key_w = (keys_w - key_gap * (n as f32 - 1.0)) / n as f32;
    let unlit = if theme_kind() == ThemeKind::Light {
        c(p.track)
    } else {
        c(p.text)
    };
    for (i, l) in lanes.iter().enumerate() {
        let col = if l.lit {
            NOTE_PALETTE[l.color].into()
        } else {
            unlit
        };
        let kx = lanes_area.x + i as f32 * (key_w + key_gap);
        draw_rounded_rectangle_corners(
            kx,
            hero.bottom() - keys_h,
            key_w,
            keys_h,
            [0.0, 0.0, 7.0, 7.0],
            col,
        );
    }
    // The art fades into the card towards the text.
    let fade_w = 880.0_f32.min(hero.w * 0.58);
    let fade_x = hero.right() - fade_w;
    let span = fade_w * 0.32;
    let step = 6.0;
    let mut dx = 0.0;
    while dx < span {
        let alpha = 1.0 - (dx + step / 2.0) / span;
        draw_rectangle(
            fade_x + dx,
            hero.y,
            step,
            hero.h,
            with_alpha(c(p.surface), alpha),
        );
        dx += step;
    }
    pop_clip();
}

const CONTINUE_TOP: f32 = 52.0;
/// The least padding above and below the resume hero's text, when the cards below need its height.
const CONTINUE_PAD_LEAST: f32 = space::S24;

/// Where the resume hero's text starts, for a hero `hero_h` high holding `content_h` of text: 52 px
/// down, or less when the hero is squeezed (the padding is then even above and below).
fn continue_top(hero_h: f32, content_h: f32) -> f32 {
    CONTINUE_TOP.min(((hero_h - content_h) / 2.0).max(CONTINUE_PAD_LEAST))
}

fn continue_pad(rail: bool) -> f32 {
    if rail { 48.0 } else { 56.0 }
}

fn continue_text_w(hero_w: f32, rail: bool) -> f32 {
    (if rail { 564.0 } else { 668.0_f32 }).min(hero_w - 2.0 * continue_pad(rail))
}

/// The hero title's style and lines. At 100 % text size: Display, on one line or two, ellipsized
/// only when two are not enough. Above it, Display when the title fits one line, else the next
/// smaller style (H1) on one line, else two lines of that one.
fn continue_title(title: &str, text_w: f32) -> (TextStyle, Vec<String>) {
    use crate::gfx::wrap_whole;
    let two = |style| {
        wrap_whole(title, style, text_w, 2)
            .unwrap_or_else(|| vec![ellipsize(title, style, text_w).into_owned()])
    };
    if neothesia_core::design::studio::text_scale() <= 1.0 {
        return (TextStyle::Display, two(TextStyle::Display));
    }
    [TextStyle::Display, TextStyle::H1]
        .into_iter()
        .find_map(|style| wrap_whole(title, style, text_w, 1).map(|lines| (style, lines)))
        .unwrap_or_else(|| (TextStyle::H1, two(TextStyle::H1)))
}

/// Where the Resume row ends, for a title of `title_lines` lines in `style`.
fn continue_end(title_lines: usize, style: TextStyle) -> f32 {
    CONTINUE_TOP
        + TextStyle::Overline.spec().line_height
        + space::S16
        + title_lines as f32 * style.spec().line_height
        + space::S16
        + TextStyle::Small.spec().line_height
        + space::S16
        + space::S12
        + 6.0
        + space::S16
        + space::S20
        + 56.0
}

fn continue_hero(hero_data: &Hero, hero: Rect, rail: bool) -> Option<HomeAction> {
    let Hero::Continue {
        title,
        composer,
        meta,
        progress,
        overline,
        path,
        position_secs,
        hand,
        mode,
        ..
    } = hero_data
    else {
        return None;
    };
    let p = theme();
    paint_hero_art(title, hero, rail);
    let text_w = continue_text_w(hero.w, rail);
    let x = hero.x + continue_pad(rail);
    let (title_style, title_lines) = continue_title(title, text_w);
    let content_h = continue_end(title_lines.len(), title_style) - CONTINUE_TOP;
    let mut y = hero.y + continue_top(hero.h, content_h);
    draw_styled_ellipsized(
        overline,
        x,
        y,
        text_w,
        TextStyle::Overline,
        c(p.accent_text),
    );
    y += TextStyle::Overline.spec().line_height + space::S16;
    for line in title_lines {
        draw_styled(&line, x, y, title_style, c(p.text));
        y += title_style.spec().line_height;
    }
    y += space::S16;
    let line = match (composer, meta.is_empty()) {
        (Some(comp), false) => format!("{comp} \u{b7} {meta}"),
        (Some(comp), true) => comp.clone(),
        (None, _) => meta.clone(),
    };
    let line = crate::gfx::drop_parts(&line, |l| text_width(l, TextStyle::Small) <= text_w);
    draw_styled_ellipsized(&line, x, y, text_w, TextStyle::Small, c(p.text_muted));
    y += TextStyle::Small.spec().line_height + space::S16 + space::S12;
    let bar_w = (if rail { 440.0 } else { 520.0_f32 }).min(text_w);
    progress_bar(
        Rect::new(x, y, bar_w, 6.0),
        *progress,
        ChipTone::Accent,
        None,
        None,
    );
    y += 6.0 + space::S16 + space::S20;

    let mut action = None;
    let resume = btn(
        "Resume",
        ButtonKind::Primary,
        ButtonSize::Large,
        Some(Icon::Play),
    );
    let rw = button_width(&resume);
    if button(id("resume"), Rect::new(x, y, rw, 56.0), &resume).clicked {
        action = Some(HomeAction::Resume {
            path: path.clone(),
            position_secs: *position_secs,
            hand: hand.clone(),
            mode: mode.clone(),
        });
    }
    let settings = btn(
        "Practice settings",
        ButtonKind::Secondary,
        ButtonSize::Large,
        None,
    );
    let sw = button_width(&settings);
    if button(
        id("settings"),
        Rect::new(x + rw + space::S16, y, sw, 56.0),
        &settings,
    )
    .clicked
    {
        action = Some(HomeAction::OpenSong(path.clone()));
    }
    action
}

const PICK_PAD_GAP: f32 = 44.0;

fn pick_copy(first_visit: bool) -> (&'static str, &'static str) {
    if first_visit {
        (
            "Pick your first song",
            "Three short pieces to get your hands moving. Each one waits for you, so you can play at your own pace.",
        )
    } else {
        (
            "Pick a song to play",
            "A few short pieces to get your hands moving again.",
        )
    }
}

/// How the "pick a song" hero divides its width: how many song cards it shows, how wide they
/// are, and the text column beside them. Cards are given up, last first, until the title and
/// the body fit whole (the title in two lines, the body in four).
struct PickLayout {
    cards: usize,
    card_w: f32,
    col_w: f32,
    title: Vec<String>,
    body: Vec<String>,
    /// Overline, title, body and button, with their gaps.
    block: f32,
}

fn pick_layout(songs: usize, first_visit: bool, hero_w: f32, rail: bool) -> PickLayout {
    use crate::gfx::{wrap_lines, wrap_whole};
    let (title, body) = pick_copy(first_visit);
    let pad = continue_pad(rail);
    let gap = PICK_PAD_GAP;
    let card_w = ((hero_w - pad - gap - 360.0 - 3.0 * gap) / 3.0).clamp(180.0, 264.0);
    let measure = |n: usize| {
        let cards_w = n as f32 * card_w + n.saturating_sub(1) as f32 * gap;
        let col_w = (hero_w - gap - cards_w - gap - pad).max(0.0);
        (
            col_w,
            wrap_whole(title, TextStyle::Display, col_w, 2),
            wrap_whole(body, TextStyle::Body, col_w.min(520.0), 4),
        )
    };
    let n_max = songs.min(3);
    let mut chosen = (1..=n_max).rev().find_map(|n| {
        let (col_w, t, b) = measure(n);
        Some((n, col_w, t?, b?))
    });
    if chosen.is_none() {
        let n = n_max.min(1);
        let (col_w, _, _) = measure(n);
        let t = wrap_lines(title, TextStyle::Display, col_w, Some(2));
        let b = wrap_lines(body, TextStyle::Body, col_w.min(520.0), Some(4));
        chosen = Some((n, col_w, t, b));
    }
    let (cards, col_w, title, body) = chosen.unwrap_or_default();
    let block = TextStyle::Overline.spec().line_height
        + space::S16
        + title.len() as f32 * TextStyle::Display.spec().line_height
        + space::S16
        + body.len() as f32 * TextStyle::Body.spec().line_height
        + 28.0
        + BUTTON_H;
    PickLayout {
        cards,
        card_w,
        col_w,
        title,
        body,
        block,
    }
}

fn pick_hero(
    songs: &[crate::song_library::models::SongRef],
    first_visit: bool,
    hero: Rect,
    rail: bool,
) -> Option<HomeAction> {
    let p = theme();
    let pad = continue_pad(rail);
    let gap = PICK_PAD_GAP;
    let lay = pick_layout(songs.len(), first_visit, hero.w, rail);
    let (card_w, n, col_w) = (lay.card_w, lay.cards, lay.col_w);
    let cards_w = n as f32 * card_w + n.saturating_sub(1) as f32 * gap;
    let cards_x = hero.right() - gap - cards_w;
    let mut action = None;

    for (i, song) in songs.iter().take(n).enumerate() {
        let length = super::data::clock(song.duration_secs as f32);
        let meta = [(length.as_str(), ChipTone::Neutral)];
        let props = MediaCardProps {
            seed: &song.title,
            title: &song.title,
            meta: &meta,
            aspect: 1.5,
            ..Default::default()
        };
        let h = media_card_height(card_w, &props);
        let r = Rect::new(
            cards_x + i as f32 * (card_w + gap),
            hero.y + (hero.h - h) / 2.0,
            card_w,
            h,
        );
        if media_card(id("pick").with(i), r, &props).clicked {
            action = Some(HomeAction::OpenSong(song.path.clone()));
        }
    }

    let x = hero.x + pad;
    let mut y = hero.y + ((hero.h - lay.block) / 2.0).max(space::S16);
    draw_styled_ellipsized(
        "Start here",
        x,
        y,
        col_w,
        TextStyle::Overline,
        c(p.accent_text),
    );
    y += TextStyle::Overline.spec().line_height + space::S16;
    for line in &lay.title {
        draw_styled(line, x, y, TextStyle::Display, c(p.text));
        y += TextStyle::Display.spec().line_height;
    }
    y += space::S16;
    for line in &lay.body {
        draw_styled(line, x, y, TextStyle::Body, c(p.text_muted));
        y += TextStyle::Body.spec().line_height;
    }
    y += 28.0;
    let browse = btn(
        "Browse the library",
        ButtonKind::Secondary,
        ButtonSize::Medium,
        None,
    );
    let bw = button_width(&browse).min(col_w.max(0.0));
    if button(id("browse"), Rect::new(x, y, bw, BUTTON_H), &browse).clicked {
        action = Some(HomeAction::OpenLibrary(None));
    }
    action
}

// ---------------------------------------------------------------- cards

/// Paints a card with its title row; returns the inner rect below the header.
fn card_with_header(rect: Rect, title: &str, right: &str) -> Rect {
    card_with_header_reserving(rect, title, right, 0.0)
}

/// [`card_with_header`], keeping `reserved` px at the right free for a link drawn by the caller.
/// A title that does not fit beside the right-hand text wraps to a second line; only when it
/// still does not fit are parts of the right-hand text dropped from the end.
fn card_with_header_reserving(rect: Rect, title: &str, right: &str, reserved: f32) -> Rect {
    let p = theme();
    paint_card(rect, true);
    let inner = rect.inset(space::CARD_PAD);
    let (lines, right) = card_head_layout(inner.w, title, right, reserved);
    let line_h = TextStyle::H2.spec().line_height;
    for (i, line) in lines.iter().enumerate() {
        draw_styled(
            line,
            inner.x,
            inner.y + i as f32 * line_h,
            TextStyle::H2,
            c(p.text),
        );
    }
    if !right.is_empty() {
        let right_w = text_width(&right, TextStyle::Small);
        draw_styled(
            &right,
            inner.right() - right_w,
            inner.y + 6.0,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    let used = card_head_used(lines.len());
    Rect::new(inner.x, inner.y + used, inner.w, (inner.h - used).max(0.0))
}

/// The lines of a card title and the right-hand text that stays, for a card `inner_w` wide
/// inside its padding.
fn card_head_layout(
    inner_w: f32,
    title: &str,
    right: &str,
    reserved: f32,
) -> (Vec<String>, String) {
    use crate::gfx::{drop_parts, wrap_lines, wrap_whole};
    let room = |right: &str| {
        let side = if right.is_empty() {
            reserved
        } else {
            text_width(right, TextStyle::Small)
        };
        (inner_w - side - if side > 0.0 { space::S12 } else { 0.0 }).max(0.0)
    };
    let right = if wrap_whole(title, TextStyle::H2, room(right), 2).is_some() {
        right.to_string()
    } else {
        drop_parts(right, |r| {
            wrap_whole(title, TextStyle::H2, room(r), 2).is_some()
        })
    };
    (
        wrap_lines(title, TextStyle::H2, room(&right), Some(2)),
        right,
    )
}

/// How far the body of a card starts below its padding, for a title of `lines` lines.
fn card_head_used(lines: usize) -> f32 {
    (lines as f32 * TextStyle::H2.spec().line_height).max(32.0) + 6.0 + space::S12
}

/// The height Today's practice needs to show every row, for a card `w` wide.
fn today_card_height(card: &TodayCard, w: f32) -> f32 {
    let inner_w = (w - 2.0 * space::CARD_PAD).max(0.0);
    let (lines, _) = card_head_layout(inner_w, card.title, &card.summary, 0.0);
    let rows: f32 = card
        .rows
        .iter()
        .map(|r| today_row_layout(r, inner_w).2)
        .sum();
    let gaps = card.rows.len().saturating_sub(1) as f32 * ROW_GAP;
    2.0 * space::CARD_PAD + card_head_used(lines.len()) + rows + gaps + space::S12 + BUTTON_H
}

/// Which rows of Today's practice to draw in `room` px, as indices in their own order. The
/// current step always stays; then the steps still to do, then the finished ones, while they fit.
fn today_rows_to_show(rows: &[(RowState, f32)], room: f32) -> Vec<usize> {
    let rank = |s: RowState| match s {
        RowState::Current => 0,
        RowState::Todo => 1,
        RowState::Done => 2,
    };
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|&i| rank(rows[i].0));
    let mut shown: Vec<usize> = Vec::new();
    let mut used = 0.0;
    for i in order {
        let h = rows[i].1 + if shown.is_empty() { 0.0 } else { ROW_GAP };
        if rows[i].0 != RowState::Current && used + h > room {
            continue;
        }
        used += h;
        shown.push(i);
    }
    shown.sort_unstable();
    shown
}

/// How a Today row lays out at width `w`: the label's lines, whether the minutes show, and the
/// row's height. The label wraps to a second line before the minutes give way.
fn today_row_layout(row: &TodayRow, w: f32) -> (Vec<String>, bool, f32) {
    use crate::gfx::{wrap_lines, wrap_whole};
    let style = match row.state {
        RowState::Current => TextStyle::BodyStrong,
        _ => TextStyle::Body,
    };
    let text_x = 16.0 + 26.0 + 14.0;
    let min_w = text_width(&format!("{} min", row.minutes), TextStyle::Small);
    let room = |show_min: bool| {
        (w - 16.0 - if show_min { min_w + space::S12 } else { 0.0 } - text_x).max(0.0)
    };
    let may_show = w >= 340.0;
    let (lines, show_min) = [may_show, false]
        .into_iter()
        .find_map(|show| wrap_whole(&row.label, style, room(show), 2).map(|l| (l, show)))
        .unwrap_or_else(|| (wrap_lines(&row.label, style, room(false), Some(2)), false));
    let h = TODAY_ROW_H.max(lines.len() as f32 * style.spec().line_height + 2.0 * space::S12);
    (lines, show_min, h)
}

fn paint_today_row(rect: Rect, row: &TodayRow) {
    let p = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    if row.state == RowState::Current {
        let r = rect.inset(1.0);
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CONTROL - 1.0, 2.0, c(p.accent));
    }
    let (mx, cy) = (rect.x + 16.0 + 13.0, rect.y + rect.h / 2.0);
    match row.state {
        RowState::Done => {
            draw_circle(mx, cy, 13.0, c(p.accent));
            draw_icon(Icon::Check, mx, cy, 16.0, c(p.on_accent));
        }
        RowState::Current => draw_circle_lines(mx, cy, 10.0, 2.0, c(p.accent)),
        RowState::Todo => draw_circle_lines(mx, cy, 10.0, 2.0, c(p.border)),
    }
    let text_x = rect.x + 16.0 + 26.0 + 14.0;
    let min_label = format!("{} min", row.minutes);
    let min_w = text_width(&min_label, TextStyle::Small);
    let (lines, show_min, _) = today_row_layout(row, rect.w);
    let (style, color) = match row.state {
        RowState::Done => (TextStyle::Body, c(p.text_muted)),
        RowState::Current => (TextStyle::BodyStrong, c(p.text)),
        RowState::Todo => (TextStyle::Body, c(p.text)),
    };
    let line_h = style.spec().line_height;
    let top = rect.y + (rect.h - lines.len() as f32 * line_h) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        let y = top + i as f32 * line_h;
        let w = draw_styled(line, text_x, y, style, color);
        if row.state == RowState::Done {
            draw_line(
                text_x,
                y + line_h / 2.0,
                text_x + w,
                y + line_h / 2.0,
                2.0,
                color,
            );
        }
    }
    if show_min {
        draw_styled(
            &min_label,
            rect.right() - 16.0 - min_w,
            rect.y + (rect.h - TextStyle::Small.spec().line_height) / 2.0,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
}

fn today_card(card: &TodayCard, rect: Rect, _rail: bool) -> Option<HomeAction> {
    let body = card_with_header(rect, card.title, &card.summary);
    let button_rect = Rect::new(body.x, body.bottom() - BUTTON_H, body.w, BUTTON_H);
    let heights: Vec<(RowState, f32)> = card
        .rows
        .iter()
        .map(|r| (r.state, today_row_layout(r, body.w).2))
        .collect();
    let mut y = body.y;
    for i in today_rows_to_show(&heights, button_rect.y - space::S12 - body.y) {
        let h = heights[i].1;
        paint_today_row(Rect::new(body.x, y, body.w, h), &card.rows[i]);
        y += h + ROW_GAP;
    }
    let props = btn(card.button, ButtonKind::Secondary, ButtonSize::Medium, None);
    button(id("today"), button_rect, &props).clicked.then(|| {
        if card.queue.is_empty() {
            HomeAction::ShowCourses
        } else {
            HomeAction::StartPractice(card.queue.clone())
        }
    })
}

fn week_card(week: &WeekCard, rect: Rect, _rail: bool) {
    let p = theme();
    let summary = format!("{} min", week.total_minutes);
    let body = card_with_header(rect, "This week", &summary);
    // The level line sits at the bottom of the card.
    let level_h = 28.0;
    let level = Rect::new(body.x, body.bottom() - level_h, body.w, level_h);
    let small_h = TextStyle::Small.spec().line_height;
    let note = "Your week fills in as you play.";
    let note_lines = crate::gfx::wrap_lines(note, TextStyle::Small, body.w, Some(2));
    let note_h = if week.empty {
        note_lines.len() as f32 * small_h + space::S8
    } else {
        0.0
    };
    let chart = Rect::new(
        body.x,
        body.y,
        body.w,
        (level.y - space::S16 - note_h - body.y).max(0.0),
    );
    if week.empty {
        paint_empty_week(chart, &week.labels);
        for (i, line) in note_lines.iter().enumerate() {
            let w = text_width(line, TextStyle::Small);
            draw_styled(
                line,
                body.x + (body.w - w) / 2.0,
                level.y - space::S16 - note_lines.len() as f32 * small_h + i as f32 * small_h,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
    } else {
        let labels = week.labels;
        bar_chart_week(chart, week.minutes, labels, 6);
    }

    let lv = format!("Lv {}", week.level);
    let lv_w = text_width(&lv, TextStyle::H3);
    draw_styled(&lv, level.x, level.y, TextStyle::H3, c(p.accent_text));
    let xp = format!("{} XP to go", week.xp_to_go);
    let show_xp = level.w >= 360.0;
    let xp_w = if show_xp {
        text_width(&xp, TextStyle::Small)
    } else {
        0.0
    };
    if show_xp {
        draw_styled(
            &xp,
            level.right() - xp_w,
            level.y + 2.0,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    let bar_x = level.x + lv_w + 14.0;
    let bar_w = (level.right() - xp_w - if show_xp { 14.0 } else { 0.0 } - bar_x).max(0.0);
    progress_bar(
        Rect::new(bar_x, level.y + (level.h - 6.0) / 2.0, bar_w, 6.0),
        week.level_progress,
        ChipTone::Accent,
        None,
        None,
    );
}

/// Seven stubs with their day labels, before anything has been played.
fn paint_empty_week(chart: Rect, labels: &[&str; 7]) {
    let p = theme();
    let line = TextStyle::Caption.spec().line_height;
    let base = chart.bottom() - line - space::S8;
    for (i, col) in crate::ui::kit::progress::week_columns(chart, *labels, None)
        .iter()
        .enumerate()
    {
        draw_rounded_rectangle(col.x, base - 8.0, col.w, 8.0, 4.0, c(p.track));
        let text = ellipsize(labels[i], TextStyle::Caption, col.w + 28.0);
        let w = text_width(&text, TextStyle::Caption);
        let ink = if i == 6 { c(p.text) } else { c(p.text_muted) };
        draw_styled(
            &text,
            col.x + (col.w - w) / 2.0,
            base + space::S8,
            TextStyle::Caption,
            ink,
        );
    }
}

fn recent_card(rows: &[RecentRow], rect: Rect) -> Option<HomeAction> {
    let p = theme();
    let mut action = None;
    if rows.is_empty() {
        paint_card(rect, true);
        let r = empty_state(
            id("recent-empty"),
            rect.inset(space::CARD_PAD),
            Icon::Music,
            "Nothing played yet",
            "Songs you play show up here with your best score.",
            None,
            Some("Open library"),
        );
        return r.secondary.then_some(HomeAction::OpenLibrary(None));
    }
    let link = "Open library";
    let link_w = text_width(link, TextStyle::Small);
    let body = card_with_header_reserving(rect, "Recently played", "", link_w);
    let head_y = rect.y + space::CARD_PAD;
    let link_rect = Rect::new(
        rect.right() - space::CARD_PAD - link_w,
        head_y + 4.0,
        link_w,
        28.0,
    );
    let res = interact(id("link"), link_rect, true, true);
    let col = lerp(c(p.accent_text), c(p.accent_hover), res.visual.hover);
    draw_styled(link, link_rect.x, head_y + 6.0, TextStyle::Small, col);
    if res.visual.focused {
        paint_focus_ring(link_rect.inset(-4.0), radius::CHIP, c(p.surface));
    }
    if res.clicked {
        action = Some(HomeAction::OpenLibrary(None));
    }
    let mut y = body.y;
    for (i, row) in rows.iter().enumerate() {
        if y + ROW_H > body.bottom() {
            break;
        }
        let props = ListRowProps {
            leading: Leading::Initial(row.title.chars().next().unwrap_or('?'), row.tint),
            title: &row.title,
            subtitle: Some(&row.subtitle),
            ..ListRowProps::default()
        };
        if list_row(
            id("recent").with(i),
            Rect::new(body.x, y, body.w, ROW_H),
            &props,
        )
        .clicked
        {
            action = Some(HomeAction::OpenSong(row.path.clone()));
        }
        y += ROW_H + 4.0;
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::home::data::{HomeSources, LocalTime, TodayItem};
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::{DeviceStatus, SidebarItem, item_rect, shell_layout, sidebar};
    use std::path::PathBuf;

    #[test]
    fn hero_art_is_deterministic_per_title() {
        assert_eq!(hero_art("Clair de Lune", 14), hero_art("Clair de Lune", 14));
        assert_ne!(hero_art("Clair de Lune", 14), hero_art("Canon in D", 14));
    }

    #[test]
    fn hero_art_lights_four_lanes_and_stays_in_the_hero() {
        for title in ["Clair de Lune", "Canon in D", "Minuet in G major"] {
            let lanes = hero_art(title, 14);
            assert_eq!(lanes.iter().filter(|l| l.lit).count(), 4, "{title}");
            for l in &lanes {
                assert!(l.color < 4);
                assert!((24.0..224.0).contains(&l.top), "{title}: {l:?}");
                assert!((48.0..128.0).contains(&l.h), "{title}: {l:?}");
            }
        }
    }

    fn returning() -> HomeData {
        use crate::progress::store::ResumeRecord;
        let sources = HomeSources {
            resume: Some(ResumeRecord {
                song_path: PathBuf::from("/songs/Clair de Lune.mid"),
                position_secs: 120.0,
                duration_secs: 292.0,
                hand: Some("Right hand".into()),
                mode: Some("Practice".into()),
                bar: Some((34, 82)),
            }),
            total_xp: 5000,
            level: 3,
            level_cost: 500,
            streak: 4,
            today: vec![TodayItem {
                part: crate::course::PracticePart::New,
                course_id: "c".into(),
                lesson_id: "1".into(),
                title: "Find middle C".into(),
                done: false,
            }],
            ..Default::default()
        };
        let now = LocalTime {
            hour: 20,
            weekday: chrono::Weekday::Mon,
            date_label: "Monday, 21 December".into(),
        };
        HomeData::build(&sources, &now)
    }

    /// Run `n` kit frames of: the sidebar, then Home, with the given pointer input.
    fn frames(
        inputs: &[FrameInput],
        data: &HomeData,
    ) -> (
        Vec<Option<crate::ui::shell::SidebarHit>>,
        Vec<Option<HomeAction>>,
    ) {
        let layout = shell_layout(1920.0);
        let device = DeviceStatus::none();
        let mut ui = HomeUi::new();
        let (mut clicks, mut actions) = (Vec::new(), Vec::new());
        kit::reset();
        for input in inputs {
            frame(input.clone(), || {
                clicks.push(sidebar(
                    &layout,
                    SidebarItem::Home,
                    &device,
                    &Default::default(),
                ));
                actions.push(draw(data, &mut ui, layout.content, layout.rail));
            });
        }
        (clicks, actions)
    }

    #[test]
    fn a_click_on_a_sidebar_item_does_not_reach_home() {
        let layout = shell_layout(1920.0);
        let r = item_rect(&layout, SidebarItem::Library);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let data = returning();
        let (clicks, actions) = frames(&[at(x, y), press(x, y), release(x, y)], &data);
        assert_eq!(
            clicks.last().copied().flatten(),
            Some(crate::ui::shell::SidebarHit::Item(SidebarItem::Library))
        );
        assert!(actions.iter().all(Option::is_none), "{actions:?}");
    }

    #[test]
    fn a_press_just_outside_the_content_area_never_reaches_a_widget() {
        // The pointer sits one pixel left of the content rect, level with Free play.
        let layout = shell_layout(1920.0);
        let y = layout.content.y + 44.0 + 34.0;
        let x = layout.content.x - 1.0;
        let data = returning();
        let (_, actions) = frames(&[at(x, y), press(x, y), release(x, y)], &data);
        assert!(actions.iter().all(Option::is_none));
    }

    #[test]
    fn home_widgets_do_click() {
        // Control for the two tests above: Free play, at the right end of the header row.
        let layout = shell_layout(1920.0);
        let free_w = button_width(&btn(
            "Free play",
            ButtonKind::Secondary,
            ButtonSize::Medium,
            None,
        ));
        let x = layout.content.right() - space::PAGE_X - free_w / 2.0;
        let y = layout.content.y + space::PAGE_TOP + HEADER_H / 2.0;
        let data = returning();
        let (_, actions) = frames(&[at(x, y), press(x, y), release(x, y)], &data);
        assert_eq!(
            actions.last().cloned().flatten(),
            Some(HomeAction::FreePlay)
        );
    }

    fn key_frame(key: crate::gfx::KeyCode) -> FrameInput {
        FrameInput {
            keys: vec![key],
            ..FrameInput::default()
        }
    }

    #[test]
    fn tab_goes_search_then_free_play_then_resume() {
        use crate::gfx::KeyCode;
        let layout = shell_layout(1920.0);
        let data = returning();
        let mut ui = HomeUi::new();
        kit::reset();
        let mut seen = Vec::new();
        for input in [
            FrameInput::default(),
            key_frame(KeyCode::Tab),
            key_frame(KeyCode::Tab),
            key_frame(KeyCode::Tab),
            FrameInput::default(),
        ] {
            frame(input, || {
                draw(&data, &mut ui, layout.content, layout.rail);
                seen.push(kit::focused());
            });
        }
        assert_eq!(seen[2], Some(id("search")), "{seen:?}");
        assert_eq!(seen[3], Some(id("free")), "{seen:?}");
        assert_eq!(seen[4], Some(id("resume")), "{seen:?}");
    }

    #[test]
    fn escape_in_a_focused_search_clears_then_blurs_and_is_never_back() {
        use crate::gfx::KeyCode;
        let layout = shell_layout(1920.0);
        let data = returning();
        let mut ui = HomeUi::new();
        ui.search.text = "elise".into();
        kit::reset();
        let shell = crate::scene::ply_scene::SceneLayout::Shell(SidebarItem::Home);
        frame(FrameInput::default(), || {
            draw(&data, &mut ui, layout.content, layout.rail);
        });
        kit::focus(id("search"));
        let run = |input: FrameInput, ui: &mut HomeUi| {
            let mut back = true;
            frame(input, || {
                draw(&data, ui, layout.content, layout.rail);
                back = crate::app::escape_goes_back(shell, false);
            });
            back
        };
        assert!(!run(key_frame(KeyCode::Escape), &mut ui));
        assert_eq!(ui.search.text, "");
        assert_eq!(kit::focused(), Some(id("search")));
        assert!(!run(key_frame(KeyCode::Escape), &mut ui));
        assert_eq!(kit::focused(), None);
        // Blurred: Escape is Back again.
        assert!(run(key_frame(KeyCode::Escape), &mut ui));
    }

    /// Draw `data` in a plain egui pass at virtual width `w`; returns the number of shapes.
    fn draw_headless(data: &HomeData, kind: ThemeKind, w: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = HomeUi::new();
        let layout = shell_layout(w);
        let mut shapes = 0;
        // Two passes: fonts apply from the second, and tweens settle.
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(w, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(w);
                    kit::begin_frame_with(FrameInput::default());
                    draw(data, &mut ui, layout.content, layout.rail);
                    kit::end_frame();
                    gfx::end_frame();
                })
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        kit::reset();
        shapes
    }

    /// The three states of the page.
    pub(crate) fn page_states() -> Vec<(&'static str, HomeData)> {
        use crate::scene::home::data::tests::{at, first_visit, returning as sources};
        let mut no_resume = sources();
        no_resume.resume = None;
        vec![
            ("returning", HomeData::build(&sources(), &at(20))),
            (
                "returning without a resume",
                HomeData::build(&no_resume, &at(9)),
            ),
            ("first visit", HomeData::build(&first_visit(), &at(9))),
            ("empty", HomeData::build(&HomeSources::default(), &at(9))),
        ]
    }

    #[test]
    fn home_draws_in_every_theme_at_every_width_without_panic() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1440.0, 1920.0, 2560.0] {
                for (name, data) in page_states() {
                    let shapes = draw_headless(&data, kind, w);
                    assert!(
                        shapes > 20,
                        "{name} in {kind:?} at {w} drew {shapes} shapes"
                    );
                }
            }
        }
    }

    #[test]
    fn today_rows_drop_the_finished_ones_first_and_never_the_current_one() {
        use RowState::{Current, Done, Todo};
        let rows = [(Done, 56.0), (Current, 56.0), (Todo, 56.0)];
        assert_eq!(today_rows_to_show(&rows, 1000.0), vec![0, 1, 2]);
        assert_eq!(today_rows_to_show(&rows, 56.0 * 2.0 + ROW_GAP), vec![1, 2]);
        assert_eq!(today_rows_to_show(&rows, 56.0), vec![1]);
        assert_eq!(today_rows_to_show(&rows, 0.0), vec![1]);
        // The nearest upcoming step wins over a later one.
        let tall = [(Done, 56.0), (Todo, 56.0), (Current, 80.0), (Todo, 56.0)];
        assert_eq!(today_rows_to_show(&tall, 80.0 + ROW_GAP + 56.0), vec![1, 2]);
    }

    /// Today's practice always shows the current step, and every step while the text is not
    /// enlarged. When room runs out, finished steps go before the ones still to do.
    #[test]
    fn today_practice_shows_the_current_step_at_every_text_size() {
        use crate::ui::kit::testing::drawn_at_scale;
        let (_, data) = page_states().remove(0);
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                let layout = shell_layout(w);
                let mut ui = HomeUi::new();
                let texts = drawn_at_scale(pct, || {
                    draw(&data, &mut ui, layout.content, layout.rail);
                });
                let shown: Vec<bool> = data
                    .today
                    .rows
                    .iter()
                    .map(|row| {
                        let first = row.label.split(' ').next().unwrap();
                        texts.iter().any(|t| t.text.contains(first))
                    })
                    .collect();
                for (row, shown) in data.today.rows.iter().zip(&shown) {
                    let ok = *shown || (row.state != RowState::Current && pct > 100);
                    assert!(ok, "{pct}% and {w}: the step {:?} is not drawn", row.label);
                }
                let todo_hidden = data
                    .today
                    .rows
                    .iter()
                    .zip(&shown)
                    .any(|(r, s)| r.state == RowState::Todo && !s);
                let done_shown = data
                    .today
                    .rows
                    .iter()
                    .zip(&shown)
                    .any(|(r, s)| r.state == RowState::Done && *s);
                assert!(
                    !(todo_hidden && done_shown),
                    "{pct}% and {w}: a finished step stays over an upcoming one"
                );
            }
        }
    }

    /// The page's returning state at `pct` % and width `w`: what is drawn, and the card rects.
    fn drawn_returning(
        data: &HomeData,
        pct: u16,
        w: f32,
    ) -> (Vec<crate::gfx::record::Drawn>, Rect, Vec<Rect>) {
        let layout = shell_layout(w);
        let mut ui = HomeUi::new();
        let mut rects = None;
        let texts = drawn_at_scale(pct, || {
            rects = Some(page_rects(
                layout.content,
                hero_height(data, layout.content, layout.rail),
            ));
            draw(data, &mut ui, layout.content, layout.rail);
        });
        let (hero, cards) = rects.unwrap();
        (texts, hero, cards)
    }

    fn drawn_steps(data: &HomeData, texts: &[crate::gfx::record::Drawn]) -> Vec<usize> {
        let first = |label: &str| label.split(' ').next().unwrap().to_string();
        (0..data.today.rows.len())
            .filter(|&i| {
                texts
                    .iter()
                    .any(|t| t.text.contains(&first(&data.today.rows[i].label)))
            })
            .collect()
    }

    fn drawn_songs(data: &HomeData, texts: &[crate::gfx::record::Drawn], recent: Rect) -> usize {
        data.recent
            .iter()
            .filter(|r| {
                texts.iter().any(|t| {
                    t.x >= recent.x && t.text.starts_with(&r.title) && t.y > recent.y + 40.0
                })
            })
            .count()
    }

    /// The title takes Display, then the next smaller style on one line, then two lines of that one.
    /// At 100 % it is as it was.
    #[test]
    fn the_hero_title_steps_down_a_style_before_it_wraps() {
        use neothesia_core::design::studio::with_text_scale;
        let w = continue_text_w(1440.0 - 2.0 * space::PAGE_X, true);
        with_text_scale(100, || {
            assert_eq!(continue_title("Clair de Lune", w).0, TextStyle::Display);
            let (style, lines) = continue_title("Moonlight Sonata Adagio", w);
            assert_eq!((style, lines.len()), (TextStyle::Display, 2));
        });
        with_text_scale(130, || {
            let (style, lines) = continue_title("Nocturne", w);
            assert_eq!((style, lines.len()), (TextStyle::Display, 1));
            let (style, lines) = continue_title("Clair de Lune", w);
            assert_eq!((style, lines.len()), (TextStyle::H1, 1), "{lines:?}");
            let (style, lines) = continue_title("Moonlight Sonata Adagio", w);
            assert_eq!((style, lines.len()), (TextStyle::H1, 2), "{lines:?}");
            assert!(continue_end(1, TextStyle::H1) < continue_end(1, TextStyle::Display));
        });
    }

    /// At 1440 and 130 % the hero's title stays on one line, so Today's practice shows all
    /// its steps, in their order, and Recently played shows at least three songs.
    #[test]
    fn home_at_1440_and_130_percent_shows_all_the_steps_and_three_songs() {
        let (_, data) = page_states().remove(0);
        let (texts, _, cards) = drawn_returning(&data, 130, 1440.0);
        assert_eq!(drawn_steps(&data, &texts), vec![0, 1, 2]);
        let ys: Vec<f32> = data
            .today
            .rows
            .iter()
            .map(|r| {
                texts
                    .iter()
                    .find(|t| {
                        t.text.contains(r.label.split(' ').next().unwrap())
                            && t.x >= cards[0].x
                            && t.x < cards[1].x
                    })
                    .unwrap()
                    .y
            })
            .collect();
        assert!(ys.windows(2).all(|p| p[0] < p[1]), "{ys:?}");
        let songs = drawn_songs(&data, &texts, cards[2]);
        assert!(songs >= 3, "{songs} songs");
    }

    /// A title that needs two lines costs the lower cards height, but the current step stays and
    /// every step that still fits is drawn.
    #[test]
    fn a_two_line_hero_title_keeps_the_current_step_and_every_step_that_fits() {
        let (_, mut data) = page_states().remove(0);
        if let Hero::Continue { title, .. } = &mut data.hero {
            *title = "Moonlight Sonata Adagio".into();
        }
        for w in [1440.0, 1920.0] {
            let (texts, hero, cards) = drawn_returning(&data, 130, w);
            let shown = drawn_steps(&data, &texts);
            let current = data
                .today
                .rows
                .iter()
                .position(|r| r.state == RowState::Current)
                .unwrap();
            assert!(shown.contains(&current), "{w}: {shown:?}");
            let expected = neothesia_core::design::studio::with_text_scale(130, || {
                let body = cards[0].inset(space::CARD_PAD);
                let (lines, _) =
                    card_head_layout(body.w, data.today.title, &data.today.summary, 0.0);
                let room = body.h - card_head_used(lines.len()) - BUTTON_H - space::S12;
                let heights: Vec<(RowState, f32)> = data
                    .today
                    .rows
                    .iter()
                    .map(|r| (r.state, today_row_layout(r, body.w).2))
                    .collect();
                today_rows_to_show(&heights, room)
            });
            assert_eq!(shown, expected, "{w}: hero {}", hero.h);
            if w == 1440.0 {
                assert!(shown.len() >= 2, "{w}: {shown:?}");
            }
        }
    }

    /// At every text size the hero's and the cards' text stays inside them and clear of its
    /// neighbours.
    #[test]
    fn home_text_stays_inside_its_boxes_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut, texts_overlapping,
        };
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                for (name, data) in page_states() {
                    let layout = shell_layout(w);
                    let mut ui = HomeUi::new();
                    let mut rects = None;
                    let texts = drawn_at_scale(pct, || {
                        rects = Some(page_rects(
                            layout.content,
                            hero_height(&data, layout.content, layout.rail),
                        ));
                        draw(&data, &mut ui, layout.content, layout.rail);
                    });
                    let (hero, cards) = rects.unwrap();
                    let boxes = [
                        ("hero", hero),
                        ("today", cards[0]),
                        ("week", cards[1]),
                        ("recent", cards[2]),
                    ];
                    let state = format!("{name} at {pct}% and {w}");
                    for p in texts_crossing(&texts, &boxes)
                        .into_iter()
                        .chain(texts_overlapping(&texts))
                        .chain(texts_cut(&texts, &[]))
                    {
                        problems.push(format!("{state}: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Home", problems);
    }

    #[test]
    fn home_draws_with_reduce_motion() {
        let total = crate::ui::theme::with_reduce_motion(true, || {
            page_states()
                .iter()
                .map(|(_, d)| draw_headless(d, ThemeKind::Dark, 1920.0))
                .sum::<usize>()
        });
        assert!(total > 0);
    }
}

#[cfg(test)]
pub(crate) mod snapshot {
    use super::*;
    use crate::gfx;
    use crate::scene::home::data::tests::{at, first_visit, returning};
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::{DeviceStatus, SidebarItem, shell_layout, sidebar};
    use neothesia_core::design::studio::ThemeKind;

    fn render_png(data: &HomeData, kind: ThemeKind, w: f32) -> image::RgbaImage {
        kit::reset();
        let mut ui = HomeUi::new();
        let layout = shell_layout(w);
        let device = DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
        let image = crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|egui_ui| {
                    let ctx = egui_ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(w);
                    kit::begin_frame_with(FrameInput::default());
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, bg);
                    sidebar(&layout, SidebarItem::Home, &device, &Default::default());
                    draw(data, &mut ui, layout.content, layout.rail);
                    kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        kit::reset();
        image
    }

    /// Writes `design/studio-stage/0c/home-*.png` through an offscreen wgpu render. Ignored by
    /// default (needs a GPU or software Vulkan adapter); see
    /// docs/superpowers/notes/2026-12-20-screenshot-harness.md.
    #[test]
    #[ignore = "needs a GPU or software GL adapter; writes PNGs, see docs/superpowers/notes/2026-12-20-screenshot-harness.md"]
    fn write_home_pngs() {
        let out =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/0c");
        std::fs::create_dir_all(&out).unwrap();
        let returning_data = HomeData::build(&returning(), &at(20));
        let first_data = HomeData::build(&first_visit(), &at(9));
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            render_png(&returning_data, kind, 1920.0)
                .save(out.join(format!("home-returning-{}.png", kind.id())))
                .unwrap();
            render_png(&first_data, kind, 1920.0)
                .save(out.join(format!("home-first-{}.png", kind.id())))
                .unwrap();
        }
        render_png(&returning_data, ThemeKind::Dark, 1440.0)
            .save(out.join("home-rail-dark.png"))
            .unwrap();
        render_png(&returning_data, ThemeKind::HighContrast, 1440.0)
            .save(out.join("home-rail-high_contrast.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let data = HomeData::build(&returning(), &at(20));
        let first = HomeData::build(&first_visit(), &at(9));
        vec![
            (
                "home-130-dark.png",
                render_png(&data, ThemeKind::Dark, 1920.0),
            ),
            (
                "home-130-rail-dark.png",
                render_png(&data, ThemeKind::Dark, 1440.0),
            ),
            (
                "home-130-first-dark.png",
                render_png(&first, ThemeKind::Dark, 1920.0),
            ),
        ]
    }
}
