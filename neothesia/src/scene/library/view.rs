//! The Library's painting and widgets. Pure of `Context`: it reads the catalog and the listed
//! songs, edits the query, and says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, space};

use super::data::{
    BEST_STAR, BEST_STAR_GAP, COL_BEST_W, COL_DIFF_W, COL_PAD, COL_PLAYS_W, CardData, Catalog,
    Column, GridLayout, LIST_HEAD_H, LIST_ROW_H, LIST_THUMB, Level, LibraryState, ListCols,
    PLAY_BTN, RowData, card_data, count_line, filter_bar_level, format_length, highlight_ranges,
    library_state, list_cols_fit, no_results_body, row_data, skeleton_count, source_labels,
};
use super::query::{LibraryQuery, LibrarySort, LibraryView, Source};
use crate::gfx::{
    WHITE, draw_circle, draw_image_cover, draw_line, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_styled, draw_styled_ellipsized, ellipsize, text_width,
};
use crate::song_library::{DifficultyBand, LengthBucket, Played, ScanProgress, SongEntry};
use crate::ui::kit::button::with_alpha;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::containers::{scroll_area_on, scroll_start_at, scroll_to};
use crate::ui::kit::display::{
    ChipTone, chip, empty_state, empty_state_height, paint_card, skeleton_alpha, star_rating,
};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::icon::draw_icon;
use crate::ui::kit::images::ImageCache;
use crate::ui::kit::images::{CoverState, paint_generated_cover};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::interact::{pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::media::{MediaCardProps, media_card, media_card_height};
use crate::ui::kit::overlay::{
    FilterLook, FilterPick, Overlays, filter_select, filter_select_width, tooltip,
};
use crate::ui::kit::progress::progress_bar;
use crate::ui::kit::segmented::{icon_segmented, segmented_fit, segmented_fit_width};
use crate::ui::kit::text_input::{TextInput, search_field};
use crate::ui::kit::{WidgetId, focus, input};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, reduce_motion, theme};
use neothesia_core::design::studio::radius;

const SEARCH_W: f32 = 440.0;
const SEARCH_W_RAIL: f32 = 320.0;
const SEARCH_PLACEHOLDER: &str = "Search songs or composers";
const SEARCH_PLACEHOLDER_SHORT: &str = "Search songs";
/// Space the search field keeps around its hint: icon, paddings and the clear button.
const SEARCH_HINT_MARGIN: f32 = 96.0;
const CONTROL_H: f32 = 48.0;
const BAR_GAP: f32 = 12.0;
const HEADER_GAP: f32 = 24.0;
const VIEW_ICON_W: f32 = 44.0;
/// Width the scroll area keeps for its scrollbar.
const SCROLL_GUTTER: f32 = 14.0;

/// What changed in the query, so the scene can re-query (and save a preference).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Source,
    Filter,
    Sort,
    View,
}

/// What the player did this frame.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// The index, in the listed songs, of the card that was opened.
    pub open: Option<usize>,
    pub free_play: bool,
    pub changed: Option<Change>,
    /// "Add a folder": the scene asks for a folder, saves it and scans again.
    pub add_folder: bool,
    /// Open Community ("Browse Community songs", "Search Community for it").
    pub community: bool,
}

/// What the scene knows that the query and the list do not.
#[derive(Debug, Default, Clone)]
pub struct PageInfo {
    /// A scan is running (and has reported).
    pub scan: Option<ScanProgress>,
    /// How many songs match the search alone (for the no-results line).
    pub without_filters: usize,
}

/// State the page keeps between frames.
pub struct LibraryUi {
    pub search: TextInput,
    pub overlays: Overlays,
    /// Scroll to the top on the next frame (the sidebar item was clicked again).
    pub scroll_top: bool,
    /// Where the page scrolled to last frame (the scroll offset the scene remembers).
    pub scroll: f32,
    /// Start the scroll area here when it is first drawn (Back from a song).
    pub restore_scroll: Option<f32>,
}

impl LibraryUi {
    pub fn new(search: &str) -> Self {
        Self {
            search: TextInput::new(80, SEARCH_PLACEHOLDER).with_text(search),
            overlays: Overlays::default(),
            scroll_top: false,
            scroll: 0.0,
            restore_scroll: None,
        }
    }
}

pub fn id(name: &str) -> WidgetId {
    WidgetId::new("library").with(name)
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

/// Draw the Library inside `content`; returns what the player chose.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    ui: &mut LibraryUi,
    query: &mut LibraryQuery,
    catalog: &Catalog,
    list: &[SongEntry],
    info: &PageInfo,
    images: &mut ImageCache,
    content: Rect,
    rail: bool,
) -> Outcome {
    // The open menu takes Escape before the page does.
    ui.overlays.handle_escape();
    push_pointer_clip(content);
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let top = content.y + space::PAGE_TOP;
    let mut out = Outcome::default();
    let state = library_state(info.scan.is_some(), catalog.songs[0], list.len());

    let (title_h, free_rect) = header(
        ui,
        query,
        catalog,
        list.len(),
        Rect::new(x, top, w, header_h()),
        rail,
    );
    let bar_y = top + title_h + HEADER_GAP;
    let mut tips = Vec::new();
    let mut body_y = bar_y;
    // An empty library has nothing to filter.
    if state != LibraryState::NoFolders {
        tips = filter_bar(
            ui,
            query,
            catalog,
            Rect::new(x, bar_y, w, CONTROL_H),
            &mut out,
        );
        body_y = bar_y + CONTROL_H + HEADER_GAP;
    }
    let body = Rect::new(x, body_y, w, (content.bottom() - body_y).max(0.0));
    match state {
        LibraryState::NoFolders => empty_library(body, &mut out),
        LibraryState::NoResults => no_results(ui, query, info, body, &mut out),
        LibraryState::Scanning | LibraryState::Songs => {
            let (songs_view, skeletons) = match &info.scan {
                Some(scan) => {
                    let card = Rect::new(body.x, body.y, body.w.min(SCAN_CARD_MAX_W), SCAN_CARD_H);
                    scan_card(card, scan);
                    let below = body.y + SCAN_CARD_H + HEADER_GAP;
                    let view = Rect::new(body.x, below, body.w, (body.bottom() - below).max(0.0));
                    let cols = super::data::grid_columns(view.w);
                    let skeletons = if query.view == LibraryView::Grid {
                        skeleton_count(list.len(), cols)
                    } else {
                        0
                    };
                    (view, skeletons)
                }
                None => (body, 0),
            };
            let opened = match query.view {
                LibraryView::Grid => grid(ui, list, skeletons, images, songs_view),
                LibraryView::List => list_view(ui, query, list, images, songs_view, &mut out),
            };
            if opened.is_some() {
                out.open = opened;
            }
        }
    }
    // Last in the Tab order: search, the filter bar, the cards, then Free play.
    if button(id("free"), free_rect, &free_props()).clicked {
        out.free_play = true;
    }
    for tip in &tips {
        tooltip(tip.id, tip.anchor, &tip.text);
    }
    ui.overlays.draw();
    pop_pointer_clip();
    out
}

/// Everything but sort and view goes back (the search and the source are filters too).
fn clear_all(ui: &mut LibraryUi, q: &mut LibraryQuery) {
    let (sort, view) = (q.sort, q.view);
    *q = LibraryQuery {
        sort,
        view,
        ..LibraryQuery::default()
    };
    ui.search.text.clear();
}

// ---------------------------------------------------------------- header

fn header_h() -> f32 {
    TextStyle::H1.spec().line_height + space::S4 + TextStyle::Small.spec().line_height
}

fn header(
    ui: &mut LibraryUi,
    query: &LibraryQuery,
    catalog: &Catalog,
    shown: usize,
    row: Rect,
    rail: bool,
) -> (f32, Rect) {
    let p = theme();
    let free_w = button_width(&free_props());
    let mid = row.y + row.h / 2.0;
    let free_rect = Rect::new(
        row.right() - free_w,
        mid - CONTROL_H / 2.0,
        free_w,
        CONTROL_H,
    );
    let search_w = if rail { SEARCH_W_RAIL } else { SEARCH_W };
    let search_rect = Rect::new(
        free_rect.x - space::S16 - search_w,
        mid - CONTROL_H / 2.0,
        search_w,
        CONTROL_H,
    );

    let search_id = id("search");
    // A narrow field falls back to the shorter hint.
    let hint =
        if text_width(SEARCH_PLACEHOLDER, TextStyle::Body) + SEARCH_HINT_MARGIN > search_rect.w {
            SEARCH_PLACEHOLDER_SHORT
        } else {
            SEARCH_PLACEHOLDER
        };
    ui.search.set_placeholder(hint);
    search_field(search_id, search_rect, &mut ui.search, true);
    // "/" focuses the search unless a text field already has focus; the frame it is typed in
    // has already passed the field by.
    if focus::focused().is_none() && input::input().typed.contains('/') {
        focus::focus(search_id);
    }
    let text_w = (search_rect.x - space::S16 - row.x).max(0.0);
    draw_styled_ellipsized("Library", row.x, row.y, text_w, TextStyle::H1, c(p.text));
    let line = count_line(catalog, query, shown);
    draw_styled_ellipsized(
        &line,
        row.x,
        row.y + TextStyle::H1.spec().line_height + space::S4,
        text_w,
        TextStyle::Small,
        c(p.text_muted),
    );
    (row.h, free_rect)
}

fn free_props() -> ButtonProps<'static> {
    btn(
        "Free play",
        ButtonKind::Secondary,
        ButtonSize::Medium,
        Some(Icon::Keys),
    )
}

// ---------------------------------------------------------------- filter bar

const LENGTH_OPTIONS: [&str; 4] = ["Any", "Under 2 min", "2\u{2013}5 min", "Over 5 min"];
const PLAYED_OPTIONS: [&str; 3] = ["Any", "Not played yet", "Played"];
/// The width of the icon-only buttons of the most compact level.
const ICON_BTN_W: f32 = 44.0;
const SORT_ICON_W: f32 = 48.0;

#[derive(Clone, Copy)]
enum Menu {
    Difficulty,
    Length,
    Played,
}

impl Menu {
    fn name(self) -> &'static str {
        match self {
            Self::Difficulty => "Difficulty",
            Self::Length => "Length",
            Self::Played => "Played",
        }
    }
}

/// What the menu shows after its label. L0: "Any" or the chosen values. Later levels: nothing
/// when inactive, otherwise "\u{b7} n" (difficulty) or "\u{b7} <short label>".
fn menu_value(menu: Menu, q: &LibraryQuery, level: Level) -> String {
    let full = level == Level::L0;
    match menu {
        Menu::Difficulty if q.bands.is_empty() => {
            if full {
                "Any".into()
            } else {
                String::new()
            }
        }
        Menu::Difficulty if full => q
            .bands
            .iter()
            .map(|b| b.label())
            .collect::<Vec<_>>()
            .join(", "),
        Menu::Difficulty => format!("\u{b7} {}", q.bands.len()),
        Menu::Length => match q.length {
            None if full => "Any".into(),
            None => String::new(),
            Some(l) if full => l.label().into(),
            Some(l) => format!("\u{b7} {}", l.label()),
        },
        Menu::Played => match q.played {
            Played::Any if full => "Any".into(),
            Played::Any => String::new(),
            Played::NotYet if full => "Not played yet".into(),
            Played::NotYet => "\u{b7} Unplayed".into(),
            Played::Played if full => "Played".into(),
            Played::Played => "\u{b7} Played".into(),
        },
    }
}

fn source_texts(catalog: &Catalog, level: Level) -> Vec<String> {
    if level >= Level::L2 {
        Source::ALL.iter().map(|s| s.label().to_string()).collect()
    } else {
        source_labels(catalog).to_vec()
    }
}

/// The look of the label menus: tighter padding at the most compact level.
fn menu_look(level: Level) -> FilterLook {
    if level == Level::L3 {
        FilterLook::Compact
    } else {
        FilterLook::Full
    }
}

fn group_gap(level: Level) -> f32 {
    if level == Level::L3 {
        space::S16
    } else {
        HEADER_GAP
    }
}

fn bar_gap(level: Level) -> f32 {
    if level == Level::L3 {
        space::S8
    } else {
        BAR_GAP
    }
}

/// The bar's controls at one level: their rects in a single row.
#[derive(Debug, Clone, PartialEq)]
struct BarLayout {
    level: Level,
    source: Rect,
    menus: [Rect; 3],
    clear: Option<Rect>,
    sort: Rect,
    view: Rect,
    /// Width of everything including the gaps (and the gap between the two groups).
    total: f32,
}

/// Lay the bar out at `level`, left group from `row.x`, right group ending at `row.right()`.
fn bar_layout(q: &LibraryQuery, catalog: &Catalog, level: Level, row: Rect) -> BarLayout {
    let gap = bar_gap(level);
    let texts = source_texts(catalog, level);
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let src_w = segmented_fit_width(&refs, level >= Level::L2);
    let menu_w: Vec<f32> = [Menu::Difficulty, Menu::Length, Menu::Played]
        .into_iter()
        .map(|m| filter_select_width(m.name(), &[&menu_value(m, q, level)], menu_look(level)))
        .collect();
    let clear_w = if level == Level::L3 {
        ICON_BTN_W
    } else {
        button_width(&clear_props())
    };
    let sort_w = if level == Level::L3 {
        SORT_ICON_W
    } else {
        filter_select_width("Sort", &[q.sort.label()], menu_look(level))
    };
    let view_w = 2.0 * VIEW_ICON_W + 8.0;

    let mut x = row.x;
    let mut take = |w: f32| {
        let r = Rect::new(x, row.y, w, CONTROL_H);
        x += w + gap;
        r
    };
    let source = take(src_w);
    let menus = [take(menu_w[0]), take(menu_w[1]), take(menu_w[2])];
    let clear = q.is_filtered().then(|| take(clear_w));
    let left_end = x - gap;
    let view = Rect::new(row.right() - view_w, row.y, view_w, CONTROL_H);
    let sort = Rect::new(view.x - gap - sort_w, row.y, sort_w, CONTROL_H);
    BarLayout {
        level,
        source,
        menus,
        clear,
        sort,
        view,
        total: (left_end - row.x) + group_gap(level) + (row.right() - sort.x),
    }
}

/// "Clear filters" as an accent text link (44 px hit area, focus ring).
fn clear_link(rect: Rect) -> bool {
    let p = theme();
    let res = interact(id("clear"), rect, true, true);
    let color = if res.visual.hover > 0.5 {
        c(p.accent_hover)
    } else {
        c(p.accent_text)
    };
    let style = TextStyle::BodyStrong;
    let w = text_width("Clear filters", style);
    draw_styled(
        "Clear filters",
        rect.x + (rect.w - w) / 2.0,
        rect.y + (rect.h - style.spec().line_height) / 2.0,
        style,
        color,
    );
    if res.visual.hover > 0.01 {
        let y = rect.y + (rect.h + style.spec().line_height) / 2.0;
        draw_line(
            rect.x + (rect.w - w) / 2.0,
            y,
            rect.x + (rect.w + w) / 2.0,
            y,
            1.5,
            color,
        );
    }
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.bg));
    }
    res.clicked
}

fn clear_props() -> ButtonProps<'static> {
    btn("Clear filters", ButtonKind::Ghost, ButtonSize::Small, None)
}

/// The level the bar needs in a row `w` wide.
fn bar_level(q: &LibraryQuery, catalog: &Catalog, w: f32) -> Level {
    filter_bar_level(
        |l| bar_layout(q, catalog, l, Rect::new(0.0, 0.0, w, CONTROL_H)).total,
        w,
    )
}

/// A tooltip to draw after the page content.
struct Tip {
    id: WidgetId,
    anchor: Rect,
    text: String,
}

/// Draw the bar in one 48 px row at `row`; returns its tooltips.
fn filter_bar(
    ui: &mut LibraryUi,
    q: &mut LibraryQuery,
    catalog: &Catalog,
    row: Rect,
    out: &mut Outcome,
) -> Vec<Tip> {
    let level = bar_level(q, catalog, row.w);
    let lay = bar_layout(q, catalog, level, row);
    let mut tips = Vec::new();

    let texts = source_texts(catalog, level);
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut src_idx = Source::ALL.iter().position(|s| *s == q.source).unwrap_or(0);
    if segmented_fit(
        id("source"),
        lay.source,
        &refs,
        &mut src_idx,
        level >= Level::L2,
        true,
    )
    .clicked
    {
        q.source = Source::ALL[src_idx];
        out.changed = Some(Change::Source);
    }

    // Difficulty: several bands at once.
    let marked: Vec<bool> = DifficultyBand::ALL
        .iter()
        .map(|b| q.bands.contains(b))
        .collect();
    let band_labels: Vec<&str> = DifficultyBand::ALL.iter().map(|b| b.label()).collect();
    match filter_select(
        id("difficulty"),
        lay.menus[0],
        "Difficulty",
        &menu_value(Menu::Difficulty, q, level),
        !q.bands.is_empty(),
        &band_labels,
        &marked,
        true,
        menu_look(level),
        &mut ui.overlays,
        true,
    ) {
        Some(FilterPick::Toggle(k)) => {
            let band = DifficultyBand::ALL[k];
            if q.bands.contains(&band) {
                q.bands.retain(|b| *b != band);
            } else {
                q.bands.push(band);
                q.bands
                    .sort_by_key(|b| DifficultyBand::ALL.iter().position(|a| a == b));
            }
            out.changed = Some(Change::Filter);
        }
        Some(FilterPick::Clear) => {
            q.bands.clear();
            out.changed = Some(Change::Filter);
        }
        _ => {}
    }

    // Length.
    let len_sel = q
        .length
        .and_then(|l| LengthBucket::ALL.iter().position(|b| *b == l))
        .map_or(0, |i| i + 1);
    let marked: Vec<bool> = (0..LENGTH_OPTIONS.len()).map(|i| i == len_sel).collect();
    match filter_select(
        id("length"),
        lay.menus[1],
        "Length",
        &menu_value(Menu::Length, q, level),
        q.length.is_some(),
        &LENGTH_OPTIONS,
        &marked,
        false,
        menu_look(level),
        &mut ui.overlays,
        true,
    ) {
        Some(FilterPick::Pick(k)) => {
            q.length = k.checked_sub(1).map(|i| LengthBucket::ALL[i]);
            out.changed = Some(Change::Filter);
        }
        Some(FilterPick::Clear) => {
            q.length = None;
            out.changed = Some(Change::Filter);
        }
        _ => {}
    }

    // Played.
    let played_sel = match q.played {
        Played::Any => 0,
        Played::NotYet => 1,
        Played::Played => 2,
    };
    let marked: Vec<bool> = (0..PLAYED_OPTIONS.len()).map(|i| i == played_sel).collect();
    match filter_select(
        id("played"),
        lay.menus[2],
        "Played",
        &menu_value(Menu::Played, q, level),
        q.played != Played::Any,
        &PLAYED_OPTIONS,
        &marked,
        false,
        menu_look(level),
        &mut ui.overlays,
        true,
    ) {
        Some(FilterPick::Pick(k)) => {
            q.played = [Played::Any, Played::NotYet, Played::Played][k.min(2)];
            out.changed = Some(Change::Filter);
        }
        Some(FilterPick::Clear) => {
            q.played = Played::Any;
            out.changed = Some(Change::Filter);
        }
        _ => {}
    }

    if let Some(rect) = lay.clear {
        let clicked = if level == Level::L3 {
            tips.push(Tip {
                id: id("clear"),
                anchor: rect,
                text: "Clear filters".into(),
            });
            icon_button(
                id("clear"),
                rect,
                Icon::Close,
                "Clear filters",
                ButtonKind::Ghost,
                true,
            )
            .clicked
        } else {
            clear_link(rect)
        };
        if clicked {
            clear_all(ui, q);
            out.changed = Some(Change::Filter);
        }
    }

    // Right-hand group: sort, then the view switch.
    let sort_labels: Vec<&str> = LibrarySort::ALL.iter().map(|s| s.label()).collect();
    let marked: Vec<bool> = LibrarySort::ALL.iter().map(|s| *s == q.sort).collect();
    let look = if level == Level::L3 {
        FilterLook::Icon(Icon::Sort)
    } else {
        menu_look(level)
    };
    if level == Level::L3 {
        tips.push(Tip {
            id: id("sort"),
            anchor: lay.sort,
            text: format!("Sort: {}", q.sort.label()),
        });
    }
    if let Some(FilterPick::Pick(k)) = filter_select(
        id("sort"),
        lay.sort,
        "Sort",
        q.sort.label(),
        false,
        &sort_labels,
        &marked,
        false,
        look,
        &mut ui.overlays,
        true,
    ) {
        q.sort = LibrarySort::ALL[k];
        out.changed = Some(Change::Sort);
    }
    let mut view_idx = usize::from(q.view == LibraryView::List);
    if icon_segmented(
        id("view"),
        lay.view,
        &[Icon::Grid, Icon::List],
        &mut view_idx,
        true,
    )
    .clicked
    {
        q.view = if view_idx == 1 {
            LibraryView::List
        } else {
            LibraryView::Grid
        };
        out.changed = Some(Change::View);
    }
    tips
}

// ---------------------------------------------------------------- grid

/// Rows beyond the viewport that are laid out and focusable, so the arrow keys can reach the
/// next row before it scrolls into view.
const OVERSCAN_ROWS: usize = 1;

fn card_props<'a>(card: &'a CardData, meta: &'a [(&'a str, ChipTone)]) -> MediaCardProps<'a> {
    MediaCardProps {
        seed: &card.title,
        title: &card.title,
        subtitle: Some(card.subtitle.as_deref().unwrap_or("")),
        meta,
        trailing: card.score.as_deref(),
        trailing_star: card.score.is_some(),
        badge: card.is_new.then_some("New"),
        hover_play: true,
        ..MediaCardProps::default()
    }
}

/// A card as tall as the tallest one: the cards share one height, and the longest title is the
/// one most likely to wrap to a second line.
fn card_template(list: &[SongEntry]) -> MediaCardProps<'_> {
    let longest = list
        .iter()
        .map(|e| e.name.as_str())
        .max_by_key(|t| t.chars().count())
        .unwrap_or("");
    MediaCardProps {
        title: longest,
        subtitle: Some(""),
        meta: &[("Medium", ChipTone::Accent)],
        ..MediaCardProps::default()
    }
}

/// The grid inside `view`; returns the index of a card that was opened.
fn grid(
    ui: &mut LibraryUi,
    list: &[SongEntry],
    skeletons: usize,
    images: &mut ImageCache,
    view: Rect,
) -> Option<usize> {
    let scroll_id = id("scroll");
    if let Some(offset) = ui.restore_scroll.take() {
        scroll_start_at(scroll_id, offset);
    }
    if std::mem::take(&mut ui.scroll_top) {
        scroll_to(scroll_id, 0.0);
    }
    let template = card_template(list);
    let layout = GridLayout::fit(
        view.w,
        view.h,
        SCROLL_GUTTER,
        list.len() + skeletons,
        |cw| media_card_height(cw, &template),
    );
    let mut opened = None;
    let state = scroll_area_on(scroll_id, view, layout.content_h, theme().bg, |content| {
        let offset = view.y - content.y;
        let rows = layout.visible_rows(offset, view.h, OVERSCAN_ROWS);
        for i in layout.cards_in(rows, list.len() + skeletons) {
            let (ox, oy) = layout.card_origin(i);
            let rect = Rect::new(content.x + ox, content.y + oy, layout.card_w, layout.card_h);
            let Some(entry) = list.get(i) else {
                skeleton_card(rect);
                continue;
            };
            let card = card_data(entry);
            let meta = [
                (card.difficulty, card.tone),
                (card.length.as_str(), ChipTone::Neutral),
            ];
            let mut props = card_props(&card, &meta);
            // Only cards that are actually on screen ask for their cover.
            let on_screen = rect.bottom() > view.y && rect.y < view.bottom();
            if on_screen && let Some(path) = &entry.cover_path {
                props.cover = Some(images.request(path));
            }
            if media_card(id("card").with(entry.id), rect, &props).clicked {
                opened = Some(i);
            }
        }
    });
    ui.scroll = state.offset;
    opened
}

// ---------------------------------------------------------------- scanning

const SCAN_CARD_H: f32 = 124.0;
const SCAN_CARD_MAX_W: f32 = 720.0;

/// A quarter-less ring turning once a second (still when motion is reduced).
fn spinner(cx: f32, cy: f32, r: f32, color: crate::gfx::Color) {
    const SEGMENTS: usize = 18;
    let start = if reduce_motion() {
        0.0
    } else {
        crate::ui::kit::input::now() as f32 * std::f32::consts::TAU
    };
    let sweep = std::f32::consts::TAU * 0.75;
    let point = |a: f32| (cx + r * a.cos(), cy + r * a.sin());
    for i in 0..SEGMENTS {
        let a0 = start + sweep * i as f32 / SEGMENTS as f32;
        let a1 = start + sweep * (i + 1) as f32 / SEGMENTS as f32;
        let (p0, p1) = (point(a0), point(a1));
        draw_line(p0.0, p0.1, p1.0, p1.1, 3.0, color);
    }
}

/// "Scanning Piano / Classical", "184 of 240", the bar and the reassurance.
fn scan_card(rect: Rect, scan: &ScanProgress) {
    let p = theme();
    paint_card(rect, true);
    let pad = space::S20;
    let inner = Rect::new(
        rect.x + pad,
        rect.y + pad,
        (rect.w - 2.0 * pad).max(0.0),
        (rect.h - 2.0 * pad).max(0.0),
    );
    let line = TextStyle::BodyStrong.spec().line_height;
    spinner(inner.x + 11.0, inner.y + line / 2.0, 9.0, c(p.accent));
    let counts = format!("{} of {}", scan.done, scan.total);
    let counts_w = text_width(&counts, TextStyle::Small);
    draw_styled(
        &counts,
        inner.right() - counts_w,
        inner.y + (line - TextStyle::Small.spec().line_height) / 2.0,
        TextStyle::Small,
        c(p.text_muted),
    );
    let title = if scan.folder.is_empty() {
        crate::wording::words().scanning.to_string()
    } else {
        format!("Scanning {}", scan.folder)
    };
    let text_x = inner.x + 22.0 + space::S12;
    draw_styled_ellipsized(
        &title,
        text_x,
        inner.y,
        (inner.right() - counts_w - space::S12 - text_x).max(0.0),
        TextStyle::BodyStrong,
        c(p.text),
    );
    let value = if scan.total == 0 {
        0.0
    } else {
        scan.done as f32 / scan.total as f32
    };
    let bar_y = inner.y + line + space::S12;
    progress_bar(
        Rect::new(inner.x, bar_y, inner.w, 6.0),
        value,
        ChipTone::Accent,
        None,
        None,
    );
    draw_styled(
        "You can play songs as they appear.",
        inner.x,
        bar_y + 6.0 + space::S12,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

/// A card-shaped placeholder that pulses once a second.
fn skeleton_card(rect: Rect) {
    let p = theme();
    let a = skeleton_alpha(crate::ui::kit::input::now());
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD, c(p.surface));
    let img_h = rect.w / (16.0 / 10.0);
    draw_rounded_rectangle_corners(
        rect.x,
        rect.y,
        rect.w,
        img_h,
        [radius::CARD, radius::CARD, 0.0, 0.0],
        with_alpha(c(p.surface_hover), a),
    );
    let (x, mut y) = (rect.x + space::S16, rect.y + img_h + space::S16);
    let inner = rect.w - 2.0 * space::S16;
    draw_rounded_rectangle(
        x,
        y,
        inner * 0.8,
        16.0,
        6.0,
        with_alpha(c(p.surface_hover), a),
    );
    y += 16.0 + space::S8;
    draw_rounded_rectangle(
        x,
        y,
        inner * 0.55,
        12.0,
        6.0,
        with_alpha(c(p.surface_raised), a),
    );
}

// ---------------------------------------------------------------- empty and no results

const TIP_W: f32 = 420.0;
const TIP_GAP: f32 = 22.0;

/// The tip under the empty library, in runs of (text, bold), flowed word by word.
const TIP: [(&str, bool); 5] = [
    (
        "Covers: put an image next to the song with the same name, or a ",
        false,
    ),
    ("cover.jpg", true),
    (" or ", false),
    ("folder.jpg", true),
    (" in its folder.", false),
];

/// Where each word of the tip goes: (word, bold, x, line) with `x` from the left of the text
/// column of width `w`.
fn tip_words(w: f32) -> (Vec<(String, bool, f32, usize)>, usize) {
    let space_w = text_width(" ", TextStyle::Caption);
    let (mut x, mut line) = (0.0_f32, 0usize);
    let mut out = Vec::new();
    for (text, bold) in TIP {
        let style = TextStyle::Caption;
        for (i, word) in text.split(' ').enumerate() {
            if i > 0 {
                x += space_w;
            }
            if word.is_empty() {
                continue;
            }
            let ww = text_width(word, style);
            if x > 0.0 && x + ww > w {
                x = 0.0;
                line += 1;
            }
            out.push((word.to_string(), bold, x, line));
            x += ww;
        }
    }
    (out, line + 1)
}

fn tip_height(w: f32) -> f32 {
    let (_, lines) = tip_words((w - 2.0 * space::S16).max(0.0));
    lines as f32 * TextStyle::Caption.spec().line_height + 2.0 * 14.0
}

fn tip_card(rect: Rect) {
    let p = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface),
    );
    let (words, _) = tip_words((rect.w - 2.0 * space::S16).max(0.0));
    let line_h = TextStyle::Caption.spec().line_height;
    for (word, bold, x, line) in words {
        // The file names are the same size as the sentence, in the brighter colour.
        let color = if bold { c(p.text) } else { c(p.text_muted) };
        let top = rect.y + 14.0 + line as f32 * line_h;
        draw_styled(
            &word,
            rect.x + space::S16 + x,
            top,
            TextStyle::Caption,
            color,
        );
    }
}

/// A centred group: the empty state, then (when given) a tip card.
#[allow(clippy::too_many_arguments)]
fn empty_page(
    body: Rect,
    icon: Icon,
    title: &str,
    copy: &str,
    primary: &str,
    secondary: Option<&str>,
    tip: bool,
    name: &str,
) -> crate::ui::kit::display::EmptyStateResponse {
    let group_h = empty_state_height(body.w, copy, true);
    let tip_w = TIP_W.min(body.w);
    let extra = if tip {
        TIP_GAP + tip_height(tip_w)
    } else {
        0.0
    };
    // Centre the empty state plus the tip as one group.
    let top = body.y - extra / 2.0;
    let res = empty_state(
        id(name),
        Rect::new(body.x, top, body.w, body.h),
        icon,
        title,
        copy,
        Some(primary),
        secondary,
    );
    if tip {
        let y = top + (body.h - group_h) / 2.0 + group_h + TIP_GAP;
        tip_card(Rect::new(
            body.x + (body.w - tip_w) / 2.0,
            y,
            tip_w,
            tip_height(tip_w),
        ));
    }
    res
}

fn empty_library(body: Rect, out: &mut Outcome) {
    let res = empty_page(
        body,
        crate::wording::words().source_icon,
        "Your library is empty",
        crate::wording::words().library_empty_body,
        crate::wording::words().library_empty_button,
        Some("Browse Community songs"),
        // Covers are found beside song files, which a browser has no way to add to.
        platform::caps().folders,
        "empty",
    );
    out.add_folder |= res.primary;
    out.community |= res.secondary;
}

fn no_results(
    ui: &mut LibraryUi,
    q: &mut LibraryQuery,
    info: &PageInfo,
    body: Rect,
    out: &mut Outcome,
) {
    let copy = no_results_body(&q.search, info.without_filters);
    let has_search = !q.search.trim().is_empty();
    let res = empty_page(
        body,
        Icon::Search,
        "No songs match",
        &copy,
        "Clear filters",
        has_search.then_some("Search Community for it"),
        false,
        "none",
    );
    if res.primary {
        clear_all(ui, q);
        out.changed = Some(Change::Filter);
    }
    out.community |= res.secondary;
}

// ---------------------------------------------------------------- list

/// `text` with the parts that match `search` on the accent tint, in a column `w` wide.
#[allow(clippy::too_many_arguments)]
fn highlighted(
    text: &str,
    search: &str,
    x: f32,
    y: f32,
    w: f32,
    style: TextStyle,
    color: crate::gfx::Color,
) {
    let p = theme();
    let shown = ellipsize(text, style, w);
    let line = style.spec().line_height;
    let (mut cx, mut at) = (x, 0);
    for r in highlight_ranges(&shown, search) {
        cx += draw_styled(&shown[at..r.start], cx, y, style, color);
        let piece = &shown[r.clone()];
        let pw = text_width(piece, style);
        draw_rounded_rectangle(
            cx - 1.0,
            y + 1.0,
            pw + 2.0,
            line - 2.0,
            4.0,
            c(p.accent_soft),
        );
        cx += draw_styled(piece, cx, y, style, c(p.accent_text));
        at = r.end;
    }
    draw_styled(&shown[at..], cx, y, style, color);
}

fn header_cell(ui_search_sort: LibrarySort, col: Column, rect: Rect) -> bool {
    let p = theme();
    let res = interact(id("col").with(col.label()), rect, true, true);
    let active = Column::of_sort(ui_search_sort) == Some(col);
    if res.visual.hover > 0.01 {
        draw_rounded_rectangle(
            rect.x,
            rect.y + 6.0,
            rect.w,
            rect.h - 12.0,
            radius::CHIP,
            with_alpha(c(p.surface_hover), res.visual.hover),
        );
    }
    let color = if active {
        c(p.accent_text)
    } else {
        c(p.text_muted)
    };
    let style = TextStyle::Small;
    let arrow = if active { 16.0 + space::S4 } else { 0.0 };
    let label = ellipsize(col.label(), style, (rect.w - arrow).max(0.0));
    let line = style.spec().line_height;
    let tw = draw_styled(&label, rect.x, rect.y + (rect.h - line) / 2.0, style, color);
    if active {
        draw_icon(
            Icon::ChevronDown,
            rect.x + tw + space::S4 + 8.0,
            rect.y + rect.h / 2.0,
            16.0,
            color,
        );
    }
    if res.visual.focused {
        paint_focus_ring(rect, radius::CHIP, c(p.bg));
    }
    res.clicked
}

/// The list's columns for a list `w` wide. Length and Last played are as wide as the widest of
/// their header (with the sort arrow when it is the sorted column) and their values.
fn fit_cols(w: f32, list: &[SongEntry], sort: LibrarySort) -> ListCols {
    let head = |col: Column, style: TextStyle| {
        let arrow = if Column::of_sort(sort) == Some(col) {
            16.0 + space::S4
        } else {
            0.0
        };
        text_width(col.label(), style) + arrow
    };
    let digits = |secs: u32| {
        let text = format_length(secs);
        let wide = |d: char| {
            text_width(
                &text.replace(|c: char| c.is_ascii_digit(), &d.to_string()),
                TextStyle::Body,
            )
        };
        wide('0').max(wide('8'))
    };
    let longest = list.iter().map(|e| e.duration_secs).max().unwrap_or(0);
    let len = head(Column::Length, TextStyle::Small).max(digits(longest));
    let last = [
        "Yesterday",
        "6 days ago",
        "Last week",
        "4 weeks ago",
        "Last month",
        "Sep 28, 2026",
    ]
    .iter()
    .map(|t| text_width(t, TextStyle::Small))
    .fold(head(Column::LastPlayed, TextStyle::Small), f32::max);
    // A pixel of margin: the cell ellipsizes on an exact comparison.
    list_cols_fit(w, len + COL_PAD + 1.0, last + COL_PAD + 1.0)
}

/// One list row: thumbnail, title and composer, then the columns, then the hover play button.
fn list_row(
    rect: Rect,
    cols: &ListCols,
    row: &RowData,
    search: &str,
    cover: Option<&CoverState>,
    id_: crate::ui::kit::WidgetId,
) -> bool {
    let p = theme();
    let res = interact(id_, rect, true, true);
    let hover = res.visual.hover.clamp(0.0, 1.0);
    if hover > 0.01 {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            with_alpha(c(p.surface_hover), hover),
        );
    } else {
        draw_line(
            rect.x,
            rect.bottom() - 0.5,
            rect.right(),
            rect.bottom() - 0.5,
            1.0,
            c(p.border),
        );
    }
    let mid = rect.y + rect.h / 2.0;
    let thumb = Rect::new(
        rect.x + cols.thumb_x,
        mid - LIST_THUMB / 2.0,
        LIST_THUMB,
        LIST_THUMB,
    );
    match cover {
        Some(CoverState::Ready(handle)) => draw_image_cover(
            handle,
            thumb.x,
            thumb.y,
            thumb.w,
            thumb.h,
            radius::CONTROL,
            WHITE,
        ),
        Some(CoverState::Loading) => {
            paint_generated_cover(thumb, radius::CONTROL, &row.title);
            let wash = (1.0 - skeleton_alpha(crate::ui::kit::input::now())).clamp(0.0, 1.0);
            draw_rounded_rectangle(
                thumb.x,
                thumb.y,
                thumb.w,
                thumb.h,
                radius::CONTROL,
                with_alpha(c(p.surface_hover), wash),
            );
        }
        _ => paint_generated_cover(thumb, radius::CONTROL, &row.title),
    }
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let text_top = mid - (title_h + sub_h) / 2.0;
    let tx = rect.x + cols.title_x;
    highlighted(
        &row.title,
        search,
        tx,
        text_top,
        cols.title_w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    if let Some(sub) = &row.subtitle {
        highlighted(
            sub,
            search,
            tx,
            text_top + title_h,
            cols.title_w,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    let cell = |x: f32, w: f32, text: &str, style: TextStyle, color: crate::gfx::Color| {
        let line = style.spec().line_height;
        draw_styled_ellipsized(text, rect.x + x, mid - line / 2.0, w, style, color);
    };
    chip(
        (
            rect.x + cols.diff_x,
            mid - crate::ui::kit::display::CHIP_H / 2.0,
        ),
        row.difficulty,
        row.tone,
        false,
    );
    cell(
        cols.len_x,
        cols.len_w - COL_PAD,
        &row.length,
        TextStyle::Body,
        c(p.text_muted),
    );
    let best_color = if row.is_new {
        c(p.accent_text)
    } else {
        c(p.text)
    };
    let best_w = text_width(&row.best, TextStyle::BodyStrong);
    cell(
        cols.best_x,
        best_w + 1.0,
        &row.best,
        TextStyle::BodyStrong,
        best_color,
    );
    if row.stars > 0 {
        star_rating(
            rect.x + cols.best_x + best_w + BEST_STAR_GAP,
            mid - BEST_STAR / 2.0,
            BEST_STAR,
            row.stars,
            5,
        );
    }
    cell(
        cols.last_x,
        cols.last_w - COL_PAD,
        &row.last_played,
        TextStyle::Small,
        c(p.text_muted),
    );
    cell(
        cols.plays_x,
        COL_PLAYS_W - COL_PAD,
        &row.plays,
        TextStyle::Body,
        c(p.text_muted),
    );
    let show_play = hover.max(f32::from(res.visual.focused));
    if show_play > 0.01 {
        let (cx, cy) = (rect.x + cols.play_x + PLAY_BTN / 2.0, mid);
        draw_circle(cx, cy, PLAY_BTN / 2.0, with_alpha(c(p.accent), show_play));
        draw_icon(
            Icon::Play,
            cx + 2.0,
            cy,
            18.0,
            with_alpha(c(p.on_accent), show_play),
        );
    }
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.bg));
    }
    res.clicked
}

/// The list inside `view`: a header that stays put and rows that scroll under it. A click on a
/// column header sets the sort. Returns the index of a row that was opened.
fn list_view(
    ui: &mut LibraryUi,
    q: &mut LibraryQuery,
    list: &[SongEntry],
    images: &mut ImageCache,
    view: Rect,
    out: &mut Outcome,
) -> Option<usize> {
    let scroll_id = id("scroll");
    if let Some(offset) = ui.restore_scroll.take() {
        scroll_start_at(scroll_id, offset);
    }
    if std::mem::take(&mut ui.scroll_top) {
        scroll_to(scroll_id, 0.0);
    }
    let rows_view = Rect::new(
        view.x,
        view.y + LIST_HEAD_H,
        view.w,
        (view.h - LIST_HEAD_H).max(0.0),
    );
    let content_h = list.len() as f32 * LIST_ROW_H;
    // Without a scrollbar the rows use the whole width.
    let w = if content_h > rows_view.h {
        (view.w - SCROLL_GUTTER).max(0.0)
    } else {
        view.w
    };
    let cols = fit_cols(w, list, q.sort);
    // The header first in the Tab order, then the rows.
    let head = |x: f32, cw: f32| Rect::new(view.x + x, view.y, cw, LIST_HEAD_H);
    let heads = [
        (Column::Title, head(cols.title_x, cols.title_w)),
        (Column::Difficulty, head(cols.diff_x, COL_DIFF_W - COL_PAD)),
        (Column::Length, head(cols.len_x, cols.len_w - COL_PAD)),
        (Column::Best, head(cols.best_x, COL_BEST_W - COL_PAD)),
        (Column::LastPlayed, head(cols.last_x, cols.last_w - COL_PAD)),
        (Column::Plays, head(cols.plays_x, COL_PLAYS_W - COL_PAD)),
    ];
    for (col, rect) in heads {
        if header_cell(q.sort, col, rect) {
            q.sort = col.sort();
            out.changed = Some(Change::Sort);
        }
    }
    draw_line(
        view.x,
        rows_view.y - 0.5,
        view.right(),
        rows_view.y - 0.5,
        1.0,
        c(theme().border),
    );

    let today = chrono::Local::now().date_naive();
    let mut opened = None;
    let state = scroll_area_on(scroll_id, rows_view, content_h, theme().bg, |content| {
        let offset = rows_view.y - content.y;
        let first = ((offset / LIST_ROW_H).floor().max(0.0) as usize).saturating_sub(OVERSCAN_ROWS);
        let last = (((offset + rows_view.h) / LIST_ROW_H).ceil().max(0.0) as usize + OVERSCAN_ROWS)
            .min(list.len());
        for (i, entry) in list.iter().enumerate().take(last).skip(first) {
            let rect = Rect::new(content.x, content.y + i as f32 * LIST_ROW_H, w, LIST_ROW_H);
            let on_screen = rect.bottom() > rows_view.y && rect.y < rows_view.bottom();
            let cover = match (&entry.cover_path, on_screen) {
                (Some(path), true) => Some(images.request(path)),
                _ => None,
            };
            let data = row_data(entry, today);
            if list_row(
                rect,
                &cols,
                &data,
                &q.search,
                cover,
                id("row").with(entry.id),
            ) {
                opened = Some(i);
            }
        }
    });
    ui.scroll = state.offset;
    opened
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::gfx::KeyCode;
    use crate::scene::library::data::list_cols;
    use crate::scene::library::data::tests::entry;
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::shell_layout;
    use neothesia_core::design::studio::ThemeKind;

    fn fixture(n: usize) -> Vec<SongEntry> {
        (0..n)
            .map(|i| entry(i, &format!("/music/f{}/s{i}.mid", i % 3)))
            .collect()
    }

    fn catalog_of(list: &[SongEntry]) -> Catalog {
        Catalog::from_entries(list, None)
    }

    /// Run kit frames of the page with `inputs`; returns the outcomes.
    fn run(
        inputs: &[FrameInput],
        ui: &mut LibraryUi,
        q: &mut LibraryQuery,
        list: &[SongEntry],
    ) -> Vec<Outcome> {
        let layout = shell_layout(1920.0);
        let catalog = catalog_of(list);
        let mut images = ImageCache::new(8);
        inputs
            .iter()
            .map(|input| {
                let mut out = Outcome::default();
                frame(input.clone(), || {
                    out = draw(
                        ui,
                        q,
                        &catalog,
                        list,
                        &PageInfo::default(),
                        &mut images,
                        layout.content,
                        layout.rail,
                    );
                });
                out
            })
            .collect()
    }

    fn key(k: KeyCode) -> FrameInput {
        keys(&[k])
    }

    #[test]
    fn tab_goes_search_then_the_filter_bar_then_cards_then_free_play() {
        let list = fixture(2);
        let mut ui = LibraryUi::new("");
        let mut q = LibraryQuery::default();
        kit::reset();
        let layout = shell_layout(1920.0);
        let catalog = catalog_of(&list);
        let mut images = ImageCache::new(8);
        let mut seen = Vec::new();
        let mut inputs = vec![FrameInput::default()];
        inputs.extend((0..10).map(|_| key(KeyCode::Tab)));
        inputs.push(FrameInput::default());
        for input in inputs {
            frame(input, || {
                draw(
                    &mut ui,
                    &mut q,
                    &catalog,
                    &list,
                    &PageInfo::default(),
                    &mut images,
                    layout.content,
                    layout.rail,
                );
                seen.push(kit::focused());
            });
        }
        let expect = [
            id("search"),
            id("source"),
            id("difficulty"),
            id("length"),
            id("played"),
            id("sort"),
            id("view"),
            id("card").with(list[0].id),
            id("card").with(list[1].id),
            id("free"),
        ];
        for (i, want) in expect.iter().enumerate() {
            assert_eq!(seen[i + 2], Some(*want), "tab {}: {seen:?}", i + 1);
        }
    }

    /// Every pair of controls in the bar is disjoint and inside the row.
    fn assert_one_clean_row(lay: &BarLayout, row: Rect) {
        let mut rects = vec![
            lay.source,
            lay.menus[0],
            lay.menus[1],
            lay.menus[2],
            lay.sort,
            lay.view,
        ];
        rects.extend(lay.clear);
        for r in &rects {
            assert_eq!(r.y, row.y, "one row: {lay:?}");
            assert_eq!(r.h, CONTROL_H);
            assert!(
                r.x >= row.x - 0.01 && r.right() <= row.right() + 0.01,
                "{r:?} outside {row:?} at {:?}",
                lay.level
            );
        }
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(
                    a.right() <= b.x + 0.01 || b.right() <= a.x + 0.01,
                    "{a:?} overlaps {b:?} at {:?}",
                    lay.level
                );
            }
        }
    }

    fn heaviest() -> LibraryQuery {
        LibraryQuery {
            source: Source::MyFolders,
            bands: vec![
                DifficultyBand::Easy,
                DifficultyBand::Medium,
                DifficultyBand::Hard,
            ],
            length: Some(LengthBucket::From2To5),
            played: Played::NotYet,
            search: "bach".into(),
            ..LibraryQuery::default()
        }
    }

    #[test]
    fn the_heaviest_filter_bar_is_one_clean_row_at_1224_and_1508() {
        let catalog = Catalog {
            songs: [5000, 4000, 900, 100],
            folders: [12, 9, 2, 1],
        };
        for w in [1224.0, 1508.0] {
            let q = heaviest();
            let row = Rect::new(0.0, 0.0, w, CONTROL_H);
            let level = bar_level(&q, &catalog, w);
            let lay = bar_layout(&q, &catalog, level, row);
            assert!(
                lay.total <= w + 0.01,
                "{level:?} is {} wide, room {w}",
                lay.total
            );
            assert_one_clean_row(&lay, row);
            assert!(lay.clear.is_some(), "Clear filters stays reachable");
        }
        // And every level that fits is clean too.
        let row = Rect::new(0.0, 0.0, 1224.0, CONTROL_H);
        assert_one_clean_row(&bar_layout(&heaviest(), &catalog, Level::L3, row), row);
    }

    #[test]
    fn the_default_bar_is_full_at_2148_and_compact_levels_are_narrower() {
        let catalog = Catalog {
            songs: [243, 212, 24, 7],
            folders: [3, 2, 1, 1],
        };
        let q = LibraryQuery::default();
        assert_eq!(bar_level(&q, &catalog, 2148.0), Level::L0);
        let widths: Vec<f32> = Level::ALL
            .iter()
            .map(|l| {
                bar_layout(
                    &heaviest(),
                    &catalog,
                    *l,
                    Rect::new(0.0, 0.0, 2000.0, CONTROL_H),
                )
                .total
            })
            .collect();
        assert!(widths.windows(2).all(|p| p[1] < p[0]), "{widths:?}");
    }

    #[test]
    fn menu_values_per_level() {
        let q = LibraryQuery {
            bands: vec![DifficultyBand::Easy, DifficultyBand::Medium],
            length: Some(LengthBucket::Under2),
            ..LibraryQuery::default()
        };
        assert_eq!(menu_value(Menu::Difficulty, &q, Level::L0), "Easy, Medium");
        assert_eq!(menu_value(Menu::Difficulty, &q, Level::L1), "\u{b7} 2");
        assert_eq!(
            menu_value(Menu::Length, &q, Level::L2),
            "\u{b7} Under 2 min"
        );
        let none = LibraryQuery::default();
        assert_eq!(menu_value(Menu::Played, &none, Level::L0), "Any");
        assert_eq!(menu_value(Menu::Played, &none, Level::L1), "");
    }

    #[test]
    fn clicking_free_play_reports_it() {
        let layout = shell_layout(1920.0);
        let props = btn(
            "Free play",
            ButtonKind::Secondary,
            ButtonSize::Medium,
            Some(Icon::Keys),
        );
        let x = layout.content.right() - space::PAGE_X - button_width(&props) / 2.0;
        let y = layout.content.y + space::PAGE_TOP + header_h() / 2.0;
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        let outs = run(
            &[at(x, y), press(x, y), release(x, y)],
            &mut ui,
            &mut q,
            &fixture(3),
        );
        assert!(outs.last().unwrap().free_play);
    }

    #[test]
    fn clicking_a_card_opens_that_song() {
        let layout = shell_layout(1920.0);
        let list = fixture(10);
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        // Settle one frame, then click the middle of the first card.
        let top = layout.content.y + space::PAGE_TOP;
        let grid_y = top + header_h() + HEADER_GAP + CONTROL_H + HEADER_GAP;
        let (x, y) = (layout.content.x + space::PAGE_X + 100.0, grid_y + 60.0);
        let outs = run(
            &[FrameInput::default(), at(x, y), press(x, y), release(x, y)],
            &mut ui,
            &mut q,
            &list,
        );
        assert_eq!(outs.last().unwrap().open, Some(0));
    }

    #[test]
    fn enter_on_a_focused_card_opens_it() {
        let list = fixture(10);
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        run(&[FrameInput::default()], &mut ui, &mut q, &list);
        kit::focus(id("card").with(list[1].id));
        let outs = run(
            &[FrameInput::default(), key(KeyCode::Enter)],
            &mut ui,
            &mut q,
            &list,
        );
        assert_eq!(outs.last().unwrap().open, Some(1));
    }

    #[test]
    fn arrow_keys_move_between_cards_including_the_next_row() {
        let list = fixture(40);
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        run(&[FrameInput::default()], &mut ui, &mut q, &list);
        kit::focus(id("card").with(list[0].id));
        run(
            &[
                FrameInput::default(),
                key(KeyCode::Right),
                FrameInput::default(),
            ],
            &mut ui,
            &mut q,
            &list,
        );
        assert_eq!(kit::focused(), Some(id("card").with(list[1].id)));
        run(
            &[key(KeyCode::Down), FrameInput::default()],
            &mut ui,
            &mut q,
            &list,
        );
        // Five columns at 1920: one row down is five cards on.
        assert_eq!(kit::focused(), Some(id("card").with(list[6].id)));
    }

    #[test]
    fn the_view_switch_and_sort_report_changes() {
        let list = fixture(3);
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        run(&[FrameInput::default()], &mut ui, &mut q, &list);
        kit::focus(id("view"));
        let outs = run(
            &[FrameInput::default(), key(KeyCode::Right)],
            &mut ui,
            &mut q,
            &list,
        );
        assert_eq!(q.view, LibraryView::List);
        assert_eq!(outs.last().unwrap().changed, Some(Change::View));
    }

    #[test]
    fn clear_filters_resets_everything_but_sort_and_view() {
        let list = fixture(3);
        let mut q = LibraryQuery {
            bands: vec![DifficultyBand::Easy],
            source: Source::MyFolders,
            sort: LibrarySort::Title,
            view: LibraryView::List,
            search: "ode".into(),
            ..LibraryQuery::default()
        };
        let mut ui = LibraryUi::new("ode");
        kit::reset();
        run(&[FrameInput::default()], &mut ui, &mut q, &list);
        // Focus the link and press Enter.
        kit::focus(id("clear"));
        let outs = run(
            &[FrameInput::default(), key(KeyCode::Enter)],
            &mut ui,
            &mut q,
            &list,
        );
        assert_eq!(q.bands, vec![]);
        assert_eq!(
            (q.source, q.sort, q.view),
            (Source::All, LibrarySort::Title, LibraryView::List)
        );
        assert_eq!(q.search, "");
        assert_eq!(ui.search.text, "");
        assert_eq!(outs.last().unwrap().changed, Some(Change::Filter));
    }

    #[test]
    fn a_covered_card_asks_for_its_cover_once_only_when_visible() {
        let mut list = fixture(5000);
        for e in &mut list {
            e.cover_path = Some(format!("/covers/{}.png", e.id).into());
        }
        let layout = shell_layout(1920.0);
        let catalog = catalog_of(&list);
        let mut images = ImageCache::new(64);
        let mut ui = LibraryUi::new("");
        let mut q = LibraryQuery::default();
        kit::reset();
        frame(FrameInput::default(), || {
            draw(
                &mut ui,
                &mut q,
                &catalog,
                &list,
                &PageInfo::default(),
                &mut images,
                layout.content,
                layout.rail,
            );
        });
        // A screenful, not the library: at most a few rows of five.
        assert!(
            images.len() > 0 && images.len() <= 5 * 4,
            "requested {}",
            images.len()
        );
    }

    /// A scene to draw: what the page is given.
    struct Scene {
        list: Vec<SongEntry>,
        q: LibraryQuery,
        info: PageInfo,
        catalog: Catalog,
    }

    impl Scene {
        fn of(list: Vec<SongEntry>) -> Self {
            let catalog = catalog_of(&list);
            Self {
                list,
                q: LibraryQuery::default(),
                info: PageInfo::default(),
                catalog,
            }
        }
    }

    /// Draw the page in a plain egui pass at virtual width `w`; returns the shape count.
    fn draw_headless(scene: &Scene, kind: ThemeKind, w: f32, images: &mut ImageCache) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = LibraryUi::new(&scene.q.search);
        let mut q = scene.q.clone();
        let layout = shell_layout(w);
        let mut shapes = 0;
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
                    draw(
                        &mut ui,
                        &mut q,
                        &scene.catalog,
                        &scene.list,
                        &scene.info,
                        images,
                        layout.content,
                        layout.rail,
                    );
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

    #[test]
    fn the_grid_draws_in_every_theme_width_and_size() {
        for n in [0, 1, 5000] {
            let scene = Scene::of(fixture(n));
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for w in [1440.0, 1920.0, 2560.0] {
                    let mut images = ImageCache::new(64);
                    let shapes = draw_headless(&scene, kind, w, &mut images);
                    assert!(shapes > 0, "{kind:?} {w} n={n}");
                    if n == 5000 {
                        assert!(
                            images.len() <= 8 * 5,
                            "no covers here, but never the whole library"
                        );
                    }
                }
            }
        }
    }

    fn scanning_info(found: usize) -> (PageInfo, usize) {
        (
            PageInfo {
                scan: Some(ScanProgress {
                    done: 184,
                    total: 240,
                    folder: "Piano / Classical".into(),
                }),
                without_filters: 0,
            },
            found,
        )
    }

    /// One scene per state, as the page would see it.
    fn state_scenes() -> Vec<(&'static str, Scene)> {
        let mut out = Vec::new();
        // No folders: an empty library.
        out.push(("empty", Scene::of(Vec::new())));
        // No results: songs exist, the search finds none.
        let mut none = Scene::of(Vec::new());
        none.catalog = Catalog {
            songs: [243, 212, 24, 7],
            folders: [12, 9, 2, 1],
        };
        none.q = LibraryQuery {
            search: "nocturne in b".into(),
            bands: vec![DifficultyBand::Hard],
            length: Some(LengthBucket::Under2),
            ..LibraryQuery::default()
        };
        none.info.without_filters = 3;
        out.push(("no results", none));
        let mut none_plain = Scene::of(Vec::new());
        none_plain.catalog = Catalog {
            songs: [243, 212, 24, 7],
            folders: [12, 9, 2, 1],
        };
        none_plain.q.bands = vec![DifficultyBand::Hard];
        out.push(("no results, no search", none_plain));
        // Scanning: with nothing found, with a few, with a full row.
        for found in [0, 2, 40] {
            let mut scene = Scene::of(showcase().into_iter().cycle().take(found).collect());
            (scene.info, _) = scanning_info(found);
            out.push(("scanning", scene));
        }
        // The list view, empty and full.
        let mut list = Scene::of(showcase());
        list.q.view = LibraryView::List;
        list.q.sort = LibrarySort::Title;
        out.push(("list", list));
        let mut list5k = Scene::of(fixture(5000));
        list5k.q.view = LibraryView::List;
        out.push(("list 5000", list5k));
        out
    }

    /// Every state's text is whole (not cut with "\u{2026}") and clear of the rest at every text size.
    #[test]
    fn library_text_is_whole_and_apart_at_every_text_size() {
        let mut scenes = state_scenes();
        scenes.push(("grid", Scene::of(showcase())));
        let mut rows = Scene::of(bach());
        rows.q = LibraryQuery {
            search: "bach".into(),
            source: Source::MyFolders,
            bands: vec![DifficultyBand::Easy, DifficultyBand::Medium],
            sort: LibrarySort::Title,
            view: LibraryView::List,
            ..LibraryQuery::default()
        };
        scenes.push(("bach list", rows));
        let mut problems = Vec::new();
        for (name, scene) in scenes.iter().filter(|(n, _)| *n != "list 5000") {
            for pct in [100, 115, 130] {
                for w in [1920.0, 1440.0] {
                    let layout = shell_layout(w);
                    let mut ui = LibraryUi::new(&scene.q.search);
                    let mut q = scene.q.clone();
                    let mut images = ImageCache::new(8);
                    let texts = drawn_at_scale(pct, || {
                        draw(
                            &mut ui,
                            &mut q,
                            &scene.catalog,
                            &scene.list,
                            &scene.info,
                            &mut images,
                            layout.content,
                            layout.rail,
                        );
                    });
                    // Titles and composers come from the files; they may end in "\u{2026}".
                    let allowed: Vec<String> = scene
                        .list
                        .iter()
                        .flat_map(|e| {
                            let card = card_data(e);
                            [Some(card.title), card.subtitle]
                        })
                        .flatten()
                        .collect();
                    let allowed: Vec<&str> = allowed.iter().map(String::as_str).collect();
                    // A search paints its matches over the same text.
                    let overlaps = if scene.q.search.is_empty() {
                        texts_overlapping(&texts)
                    } else {
                        Vec::new()
                    };
                    for p in texts_cut(&texts, &allowed).into_iter().chain(overlaps) {
                        problems.push(format!("{name} at {pct}% and {w}: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Library", problems);
    }

    #[test]
    fn every_grid_card_fits_its_cell_at_every_text_size() {
        let list = showcase();
        for pct in [100, 115, 130] {
            drawn_at_scale(pct, || {
                let template = card_template(&list);
                for card_w in (180..=320).step_by(10).map(|w| w as f32) {
                    let cell_h = media_card_height(card_w, &template);
                    for e in &list {
                        let card = card_data(e);
                        let meta = [
                            (card.difficulty, card.tone),
                            (card.length.as_str(), ChipTone::Neutral),
                        ];
                        let own = media_card_height(card_w, &card_props(&card, &meta));
                        assert!(
                            own <= cell_h + 0.01,
                            "{} at {pct}% and {card_w} px: {own} > {cell_h}",
                            e.name
                        );
                    }
                }
            });
        }
    }

    #[test]
    fn every_state_draws_in_every_theme() {
        for (name, scene) in state_scenes() {
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for w in [1440.0, 1920.0] {
                    let mut images = ImageCache::new(64);
                    assert!(
                        draw_headless(&scene, kind, w, &mut images) > 0,
                        "{name} {kind:?} {w}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_list_of_5000_asks_only_for_the_covers_on_screen() {
        let mut list = fixture(5000);
        for e in &mut list {
            e.cover_path = Some(format!("/covers/{}.png", e.id).into());
        }
        let mut scene = Scene::of(list);
        scene.q.view = LibraryView::List;
        let mut images = ImageCache::new(64);
        draw_headless(&scene, ThemeKind::Dark, 1920.0, &mut images);
        assert!(
            images.len() > 0 && images.len() <= 16,
            "requested {}",
            images.len()
        );
    }

    /// Run `frames` of the page for `scene`, returning the outcomes.
    fn run_scene(scene: &Scene, inputs: &[FrameInput]) -> (Vec<Outcome>, LibraryQuery) {
        let layout = shell_layout(1920.0);
        let mut ui = LibraryUi::new(&scene.q.search);
        let mut q = scene.q.clone();
        let mut images = ImageCache::new(8);
        let outs = inputs
            .iter()
            .map(|input| {
                let mut out = Outcome::default();
                frame(input.clone(), || {
                    out = draw(
                        &mut ui,
                        &mut q,
                        &scene.catalog,
                        &scene.list,
                        &scene.info,
                        &mut images,
                        layout.content,
                        layout.rail,
                    );
                });
                out
            })
            .collect();
        (outs, q)
    }

    /// The centre of the first (primary) or second button of the empty state at 1920.
    fn empty_buttons(scene: &Scene) -> (Rect, Option<Rect>) {
        use crate::ui::kit::display::empty_button_rects;
        let layout = shell_layout(1920.0);
        let top = layout.content.y + space::PAGE_TOP;
        let bar = scene.catalog.songs[0] > 0;
        let body_y = top + header_h() + HEADER_GAP + if bar { CONTROL_H + HEADER_GAP } else { 0.0 };
        let body = Rect::new(
            layout.content.x + space::PAGE_X,
            body_y,
            layout.content.w - 2.0 * space::PAGE_X,
            layout.content.bottom() - body_y,
        );
        let (copy, primary, secondary) = if bar {
            (
                no_results_body(&scene.q.search, scene.info.without_filters),
                "Clear filters",
                (!scene.q.search.trim().is_empty()).then_some("Search Community for it"),
            )
        } else {
            (
                "Point Sonicthesia at a folder of MIDI files. Songs in every subfolder show up here.".to_string(),
                "Add a folder",
                Some("Browse Community songs"),
            )
        };
        let extra = if bar {
            0.0
        } else {
            TIP_GAP + tip_height(TIP_W.min(body.w))
        };
        let rect = Rect::new(body.x, body.y - extra / 2.0, body.w, body.h);
        empty_button_rects(rect, "", &copy, Some(primary), secondary)
    }

    fn click_at(r: Rect) -> [FrameInput; 3] {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        [at(x, y), press(x, y), release(x, y)]
    }

    #[test]
    fn the_widest_best_cell_ends_16px_before_last_played() {
        let text_w = text_width("100%", TextStyle::BodyStrong);
        let stars_w = 5.0 * BEST_STAR + 4.0 * 4.0;
        for w in [1210.0, 1494.0, 2000.0] {
            let cols = list_cols(w);
            let right = cols.best_x + text_w + BEST_STAR_GAP + stars_w;
            assert!(
                right + 16.0 <= cols.last_x,
                "{w}: {right} vs {}",
                cols.last_x
            );
        }
    }

    #[test]
    fn the_empty_library_buttons_ask_to_add_a_folder_and_to_browse_community() {
        let scene = Scene::of(Vec::new());
        let (primary, secondary) = empty_buttons(&scene);
        let (outs, _) = run_scene(&scene, &click_at(primary));
        assert!(outs[2].add_folder && !outs[2].community);
        let (outs, _) = run_scene(&scene, &click_at(secondary.expect("two buttons")));
        assert!(outs[2].community && !outs[2].add_folder);
    }

    #[test]
    fn no_results_clears_the_filters_or_searches_community() {
        let scene = state_scenes()
            .into_iter()
            .find(|(n, _)| *n == "no results")
            .unwrap()
            .1;
        let (primary, secondary) = empty_buttons(&scene);
        let (outs, q) = run_scene(&scene, &click_at(primary));
        assert_eq!(outs[2].changed, Some(Change::Filter));
        assert!(!q.is_filtered(), "everything but sort and view is reset");
        let (outs, _) = run_scene(&scene, &click_at(secondary.expect("a search is set")));
        assert!(outs[2].community);
    }

    #[test]
    fn no_results_without_a_search_has_no_community_button() {
        let scene = state_scenes()
            .into_iter()
            .find(|(n, _)| *n == "no results, no search")
            .unwrap()
            .1;
        assert!(empty_buttons(&scene).1.is_none());
    }

    #[test]
    fn a_column_header_sets_the_sort() {
        let mut scene = Scene::of(showcase());
        scene.q.view = LibraryView::List;
        let layout = shell_layout(1920.0);
        let top = layout.content.y + space::PAGE_TOP;
        let head_y = top + header_h() + HEADER_GAP + CONTROL_H + HEADER_GAP + LIST_HEAD_H / 2.0;
        let content_w = layout.content.w - 2.0 * space::PAGE_X;
        let cols = list_cols(content_w);
        let x0 = layout.content.x + space::PAGE_X;
        for (col, x) in [
            (Column::Title, cols.title_x),
            (Column::Difficulty, cols.diff_x),
            (Column::Length, cols.len_x),
            (Column::Best, cols.best_x),
            (Column::LastPlayed, cols.last_x),
            (Column::Plays, cols.plays_x),
        ] {
            let (px, py) = (x0 + x + 10.0, head_y);
            let (outs, q) = run_scene(&scene, &[at(px, py), press(px, py), release(px, py)]);
            assert_eq!(outs[2].changed, Some(Change::Sort), "{col:?}");
            assert_eq!(q.sort, col.sort(), "{col:?}");
        }
    }

    #[test]
    fn clicking_a_list_row_opens_that_song() {
        let mut scene = Scene::of(showcase());
        scene.q.view = LibraryView::List;
        let layout = shell_layout(1920.0);
        let top = layout.content.y + space::PAGE_TOP;
        let rows_y = top + header_h() + HEADER_GAP + CONTROL_H + HEADER_GAP + LIST_HEAD_H;
        let (px, py) = (
            layout.content.x + space::PAGE_X + 300.0,
            rows_y + 2.0 * LIST_ROW_H + LIST_ROW_H / 2.0,
        );
        let (outs, _) = run_scene(&scene, &[at(px, py), press(px, py), release(px, py)]);
        assert_eq!(outs[2].open, Some(2));
    }

    /// The mockup's songs: (title, composer, difficulty 1-10, seconds, best %, stars).
    const SHOWCASE: [(&str, &str, u8, u32, u8, u8); 15] = [
        ("Clair de lune", "Claude Debussy", 9, 302, 0, 0),
        ("Gymnop\u{e9}die No. 1", "Erik Satie", 5, 190, 91, 4),
        ("F\u{fc}r Elise", "Ludwig van Beethoven", 5, 174, 88, 4),
        ("Maple Leaf Rag", "Scott Joplin", 8, 202, 64, 2),
        (
            "Nocturne Op. 9 No. 2",
            "Fr\u{e9}d\u{e9}ric Chopin",
            8,
            270,
            0,
            0,
        ),
        ("Prelude in C major", "Johann Sebastian Bach", 2, 140, 97, 5),
        ("Canon in D", "Johann Pachelbel", 6, 285, 79, 3),
        ("Minuet in G major", "Christian Petzold", 2, 105, 100, 5),
        ("The Entertainer", "Scott Joplin", 5, 220, 72, 3),
        ("Tr\u{e4}umerei", "Robert Schumann", 5, 168, 0, 0),
        ("Ode to Joy", "Ludwig van Beethoven", 2, 80, 95, 5),
        ("Greensleeves", "Traditional", 3, 125, 84, 4),
        ("Arabesque No. 1", "Claude Debussy", 9, 252, 58, 2),
        ("Turkish March", "Wolfgang Amadeus Mozart", 9, 210, 0, 0),
        (
            "Prelude in E minor",
            "Fr\u{e9}d\u{e9}ric Chopin",
            5,
            130,
            81,
            4,
        ),
    ];

    fn song(
        i: usize,
        title: &str,
        composer: &str,
        difficulty: u8,
        secs: u32,
        best: u8,
        stars: u8,
    ) -> SongEntry {
        let mut e = entry(
            i,
            &format!("/music/{}/{}.mid", composer.replace(' ', "_"), i),
        );
        e.name = title.to_string();
        e.composer = Some(composer.to_string());
        e.difficulty = difficulty;
        e.duration_secs = secs;
        e.best_score = (best > 0).then_some(f32::from(best));
        e.best_stars = stars;
        e.play_count = if best > 0 { 3 + (i as u32 * 7) % 25 } else { 0 };
        e.last_played_at = (best > 0).then(|| {
            chrono::Utc::now() - chrono::Duration::days([0, 1, 3, 9, 16, 0, 40, 2][i % 8])
        });
        e
    }

    /// The Library mockup's songs.
    fn showcase() -> Vec<SongEntry> {
        SHOWCASE
            .iter()
            .enumerate()
            .map(|(i, s)| song(i, s.0, s.1, s.2, s.3, s.4, s.5))
            .collect()
    }

    /// The list mockup's songs, A to Z.
    fn bach() -> Vec<SongEntry> {
        const LIST: [(&str, u8, u32, u8, u8); 10] = [
            ("Air on the G String", 5, 185, 86, 4),
            ("Invention No. 1 in C major", 5, 90, 92, 4),
            ("Invention No. 4 in D minor", 5, 70, 0, 0),
            ("Invention No. 8 in F major", 5, 65, 74, 3),
            ("Invention No. 13 in A minor", 5, 85, 0, 0),
            ("Jesu, Joy of Man\u{2019}s Desiring", 5, 200, 69, 3),
            ("Little Prelude in C major", 2, 50, 100, 5),
            ("Little Prelude in F major", 2, 75, 98, 5),
            ("Prelude in C major", 2, 140, 97, 5),
            ("Prelude in C minor", 5, 100, 81, 4),
        ];
        LIST.iter()
            .enumerate()
            .map(|(i, s)| {
                let mut e = song(i, s.0, "Johann Sebastian Bach", s.1, s.2, s.3, s.4);
                e.file_path = format!("/music/bach/{i}.mid").into();
                e.last_played_at = (s.3 > 0).then(|| {
                    chrono::Utc::now()
                        - chrono::Duration::days([1, 3, 0, 9, 0, 10, 16, 0, 0, 45][i])
                });
                e
            })
            .collect()
    }

    /// Write a small gradient PNG and return its path.
    fn gradient_png(
        dir: &std::path::Path,
        name: &str,
        a: [u8; 3],
        b: [u8; 3],
    ) -> std::path::PathBuf {
        let img = image::RgbaImage::from_fn(160, 100, |x, y| {
            let t = (x as f32 / 159.0 + y as f32 / 99.0) / 2.0;
            let mix = |i: usize| (f32::from(a[i]) * (1.0 - t) + f32::from(b[i]) * t) as u8;
            image::Rgba([mix(0), mix(1), mix(2), 255])
        });
        let path = dir.join(name);
        img.save(&path).unwrap();
        path
    }

    /// Give some songs a real cover image (a generated gradient), the rest none.
    fn with_covers(list: &mut [SongEntry], dir: &std::path::Path, every: usize) {
        const PALETTE: [([u8; 3], [u8; 3]); 5] = [
            ([14, 26, 58], [59, 78, 134]),
            ([244, 217, 196], [180, 111, 126]),
            ([233, 201, 142], [199, 139, 71]),
            ([21, 43, 41], [95, 208, 190]),
            ([37, 30, 56], [183, 156, 255]),
        ];
        for (i, e) in list.iter_mut().enumerate() {
            if i % every == 0 {
                let (a, b) = PALETTE[(i / every) % PALETTE.len()];
                e.cover_path = Some(gradient_png(dir, &format!("cover{i}.png"), a, b));
            }
        }
    }

    /// Render the page to a PNG (wgpu offscreen). Covers are waited for.
    fn render_png(scene: &Scene, kind: ThemeKind, w: f32) -> image::RgbaImage {
        use crate::gfx;
        use crate::ui::shell::{DeviceStatus, SidebarItem, sidebar};
        kit::reset();
        let mut ui = LibraryUi::new(&scene.q.search);
        let mut q = scene.q.clone();
        let layout = shell_layout(w);
        let mut images = ImageCache::new(32);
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
                    images.poll();
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, bg);
                    sidebar(&layout, SidebarItem::Library, &device, &Default::default());
                    draw(
                        &mut ui,
                        &mut q,
                        &scene.catalog,
                        &scene.list,
                        &scene.info,
                        &mut images,
                        layout.content,
                        layout.rail,
                    );
                    kit::end_frame();
                    gfx::end_frame();
                });
            // Let the cover decoder finish, then show the covers.
            for _ in 0..40 {
                harness.step();
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            harness.run();
            harness.render().expect("offscreen render")
        });
        kit::reset();
        image
    }

    /// `cargo test -p neothesia write_library_pngs -- --ignored`; set `LIBRARY_PNG_DIR` to
    /// write somewhere other than `design/studio-stage/1`.
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_library_pngs() {
        let out = std::env::var_os("LIBRARY_PNG_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/1")
            });
        std::fs::create_dir_all(&out).unwrap();
        let covers = tempfile::tempdir().unwrap();
        let catalog = Catalog {
            songs: [243, 212, 24, 7],
            folders: [12, 9, 2, 1],
        };

        let mut grid = showcase();
        with_covers(&mut grid, covers.path(), 3);
        let mut grid_scene = Scene::of(grid);
        grid_scene.catalog = catalog.clone();
        for kind in [ThemeKind::Dark, ThemeKind::HighContrast] {
            render_png(&grid_scene, kind, 1920.0)
                .save(out.join(format!("library-grid-{}.png", kind.id())))
                .unwrap();
        }
        render_png(&grid_scene, ThemeKind::Light, 1440.0)
            .save(out.join("library-grid-rail-light.png"))
            .unwrap();

        let mut rows = bach();
        with_covers(&mut rows, covers.path(), 2);
        let mut list_scene = Scene::of(rows);
        list_scene.catalog = catalog.clone();
        list_scene.q = LibraryQuery {
            search: "bach".into(),
            source: Source::MyFolders,
            bands: vec![DifficultyBand::Easy, DifficultyBand::Medium],
            sort: LibrarySort::Title,
            view: LibraryView::List,
            ..LibraryQuery::default()
        };
        render_png(&list_scene, ThemeKind::Light, 1920.0)
            .save(out.join("library-list-light.png"))
            .unwrap();

        let empty = Scene::of(Vec::new());
        render_png(&empty, ThemeKind::Dark, 1920.0)
            .save(out.join("library-empty-dark.png"))
            .unwrap();

        let none = state_scenes()
            .into_iter()
            .find(|(n, _)| *n == "no results")
            .unwrap()
            .1;
        render_png(&none, ThemeKind::Dark, 1920.0)
            .save(out.join("library-noresults-dark.png"))
            .unwrap();

        let mut found = vec![
            song(
                0,
                "Waltz in A minor",
                "Fr\u{e9}d\u{e9}ric Chopin",
                5,
                150,
                0,
                0,
            ),
            song(
                1,
                "Swan Lake theme",
                "Pyotr Ilyich Tchaikovsky",
                5,
                190,
                0,
                0,
            ),
        ];
        with_covers(&mut found, covers.path(), 2);
        let mut scanning = Scene::of(found);
        scanning.catalog = Catalog {
            songs: [184, 184, 0, 0],
            folders: [3, 3, 0, 0],
        };
        (scanning.info, _) = scanning_info(2);
        render_png(&scanning, ThemeKind::Dark, 1920.0)
            .save(out.join("library-scanning-dark.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let covers = tempfile::tempdir().unwrap();
        let catalog = Catalog {
            songs: [243, 212, 24, 7],
            folders: [12, 9, 2, 1],
        };
        let mut grid = showcase();
        with_covers(&mut grid, covers.path(), 3);
        let mut grid_scene = Scene::of(grid);
        grid_scene.catalog = catalog.clone();
        let mut rows = bach();
        with_covers(&mut rows, covers.path(), 2);
        let mut list_scene = Scene::of(rows);
        list_scene.catalog = catalog;
        list_scene.q = LibraryQuery {
            search: "bach".into(),
            source: Source::MyFolders,
            bands: vec![DifficultyBand::Easy, DifficultyBand::Medium],
            sort: LibrarySort::Title,
            view: LibraryView::List,
            ..LibraryQuery::default()
        };
        vec![
            (
                "library-130-dark.png",
                render_png(&grid_scene, ThemeKind::Dark, 1920.0),
            ),
            (
                "library-130-rail-dark.png",
                render_png(&grid_scene, ThemeKind::Dark, 1440.0),
            ),
            (
                "library-130-list-dark.png",
                render_png(&list_scene, ThemeKind::Dark, 1920.0),
            ),
            (
                "library-130-list-rail-dark.png",
                render_png(&list_scene, ThemeKind::Dark, 1440.0),
            ),
        ]
    }
}
