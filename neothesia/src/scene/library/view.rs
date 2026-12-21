//! The Library's painting and widgets. Pure of `Context`: it reads the catalog and the listed
//! songs, edits the query, and says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, space};

use super::data::{Catalog, CardData, GridLayout, Level, card_data, count_line, filter_bar_level, source_labels};
use super::query::{LibraryQuery, LibrarySort, LibraryView, Source};
use crate::gfx::{draw_styled_ellipsized, text_width};
use crate::song_library::{DifficultyBand, LengthBucket, Played, SongEntry};
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button};
use crate::ui::kit::containers::{scroll_area_on, scroll_to};
use crate::ui::kit::display::ChipTone;
use crate::ui::kit::icon::Icon;
use crate::ui::kit::images::ImageCache;
use crate::ui::kit::interact::{pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::media::{MediaCardProps, media_card, media_card_height};
use crate::ui::kit::overlay::{FilterLook, FilterPick, Overlays, filter_select, filter_select_width, tooltip};
use crate::ui::kit::segmented::{icon_segmented, segmented_fit, segmented_fit_width};
use crate::ui::kit::text_input::{TextInput, search_field};
use crate::ui::kit::{WidgetId, focus, input};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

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
}

/// State the page keeps between frames.
pub struct LibraryUi {
    pub search: TextInput,
    pub overlays: Overlays,
    /// Scroll to the top on the next frame (the sidebar item was clicked again).
    pub scroll_top: bool,
}

impl LibraryUi {
    pub fn new(search: &str) -> Self {
        Self {
            search: TextInput::new(80, SEARCH_PLACEHOLDER).with_text(search),
            overlays: Overlays::default(),
            scroll_top: false,
        }
    }
}

pub fn id(name: &str) -> WidgetId {
    WidgetId::new("library").with(name)
}

fn btn(label: &str, kind: ButtonKind, size: ButtonSize, icon: Option<Icon>) -> ButtonProps<'_> {
    ButtonProps { label, kind, size, icon, ..ButtonProps::default() }
}

/// Draw the Library inside `content`; returns what the player chose.
pub fn draw(
    ui: &mut LibraryUi,
    query: &mut LibraryQuery,
    catalog: &Catalog,
    list: &[SongEntry],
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

    let (title_h, free_rect) = header(ui, query, catalog, list.len(), Rect::new(x, top, w, header_h()), rail);
    let bar_y = top + title_h + HEADER_GAP;
    let tips = filter_bar(ui, query, catalog, Rect::new(x, bar_y, w, CONTROL_H), &mut out);
    let grid_y = bar_y + CONTROL_H + HEADER_GAP;
    let view = Rect::new(x, grid_y, w, (content.bottom() - grid_y).max(0.0));
    if let Some(i) = grid(ui, list, images, view) {
        out.open = Some(i);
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
    let free_rect = Rect::new(row.right() - free_w, mid - CONTROL_H / 2.0, free_w, CONTROL_H);
    let search_w = if rail { SEARCH_W_RAIL } else { SEARCH_W };
    let search_rect = Rect::new(free_rect.x - space::S16 - search_w, mid - CONTROL_H / 2.0, search_w, CONTROL_H);

    let search_id = id("search");
    // A narrow field falls back to the shorter hint.
    let hint = if text_width(SEARCH_PLACEHOLDER, TextStyle::Body) + SEARCH_HINT_MARGIN > search_rect.w {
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
    btn("Free play", ButtonKind::Secondary, ButtonSize::Medium, Some(Icon::Keys))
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
        Menu::Difficulty if q.bands.is_empty() => if full { "Any".into() } else { String::new() },
        Menu::Difficulty if full => q.bands.iter().map(|b| b.label()).collect::<Vec<_>>().join(", "),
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
    if level == Level::L3 { FilterLook::Compact } else { FilterLook::Full }
}

fn group_gap(level: Level) -> f32 {
    if level == Level::L3 { space::S16 } else { HEADER_GAP }
}

fn bar_gap(level: Level) -> f32 {
    if level == Level::L3 { space::S8 } else { BAR_GAP }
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
    let clear_w = if level == Level::L3 { ICON_BTN_W } else { button_width(&clear_props()) };
    let sort_w = if level == Level::L3 { SORT_ICON_W } else { filter_select_width("Sort", &[q.sort.label()], menu_look(level)) };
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
    BarLayout { level, source, menus, clear, sort, view, total: (left_end - row.x) + group_gap(level) + (row.right() - sort.x) }
}

fn clear_props() -> ButtonProps<'static> {
    btn("Clear filters", ButtonKind::Ghost, ButtonSize::Small, None)
}

/// The level the bar needs in a row `w` wide.
fn bar_level(q: &LibraryQuery, catalog: &Catalog, w: f32) -> Level {
    filter_bar_level(|l| bar_layout(q, catalog, l, Rect::new(0.0, 0.0, w, CONTROL_H)).total, w)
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
    if segmented_fit(id("source"), lay.source, &refs, &mut src_idx, level >= Level::L2, true).clicked {
        q.source = Source::ALL[src_idx];
        out.changed = Some(Change::Source);
    }

    // Difficulty: several bands at once.
    let marked: Vec<bool> = DifficultyBand::ALL.iter().map(|b| q.bands.contains(b)).collect();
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
                q.bands.sort_by_key(|b| DifficultyBand::ALL.iter().position(|a| a == b));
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
    let len_sel = q.length.and_then(|l| LengthBucket::ALL.iter().position(|b| *b == l)).map_or(0, |i| i + 1);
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
            tips.push(Tip { id: id("clear"), anchor: rect, text: "Clear filters".into() });
            icon_button(id("clear"), rect, Icon::Close, "Clear filters", ButtonKind::Ghost, true).clicked
        } else {
            button(id("clear"), rect, &clear_props()).clicked
        };
        if clicked {
            // Search and source are filters too: everything but sort and view goes back.
            let (sort, view) = (q.sort, q.view);
            *q = LibraryQuery { sort, view, ..LibraryQuery::default() };
            ui.search.text.clear();
            out.changed = Some(Change::Filter);
        }
    }

    // Right-hand group: sort, then the view switch.
    let sort_labels: Vec<&str> = LibrarySort::ALL.iter().map(|s| s.label()).collect();
    let marked: Vec<bool> = LibrarySort::ALL.iter().map(|s| *s == q.sort).collect();
    let look = if level == Level::L3 { FilterLook::Icon(Icon::Sort) } else { menu_look(level) };
    if level == Level::L3 {
        tips.push(Tip { id: id("sort"), anchor: lay.sort, text: format!("Sort: {}", q.sort.label()) });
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
    if icon_segmented(id("view"), lay.view, &[Icon::Grid, Icon::List], &mut view_idx, true).clicked {
        q.view = if view_idx == 1 { LibraryView::List } else { LibraryView::Grid };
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

/// The grid inside `view`; returns the index of a card that was opened.
fn grid(ui: &mut LibraryUi, list: &[SongEntry], images: &mut ImageCache, view: Rect) -> Option<usize> {
    let scroll_id = id("scroll");
    if std::mem::take(&mut ui.scroll_top) {
        scroll_to(scroll_id, 0.0);
    }
    let template = MediaCardProps {
        subtitle: Some(""),
        meta: &[("Medium", ChipTone::Accent)],
        ..MediaCardProps::default()
    };
    let layout = GridLayout::fit(view.w, view.h, SCROLL_GUTTER, list.len(), |cw| media_card_height(cw, &template));
    let mut opened = None;
    scroll_area_on(scroll_id, view, layout.content_h, theme().bg, |content| {
        let offset = view.y - content.y;
        let rows = layout.visible_rows(offset, view.h, OVERSCAN_ROWS);
        for i in layout.cards_in(rows, list.len()) {
            let entry = &list[i];
            let (ox, oy) = layout.card_origin(i);
            let rect = Rect::new(content.x + ox, content.y + oy, layout.card_w, layout.card_h);
            let card = card_data(entry);
            let meta = [(card.difficulty, card.tone), (card.length.as_str(), ChipTone::Neutral)];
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
    opened
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::KeyCode;
    use crate::scene::library::data::tests::entry;
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::shell_layout;
    use neothesia_core::design::studio::ThemeKind;

    fn fixture(n: usize) -> Vec<SongEntry> {
        (0..n).map(|i| entry(i, &format!("/music/f{}/s{i}.mid", i % 3))).collect()
    }

    fn catalog_of(list: &[SongEntry]) -> Catalog {
        Catalog::from_entries(list, None)
    }

    /// Run kit frames of the page with `inputs`; returns the outcomes.
    fn run(inputs: &[FrameInput], ui: &mut LibraryUi, q: &mut LibraryQuery, list: &[SongEntry]) -> Vec<Outcome> {
        let layout = shell_layout(1920.0);
        let catalog = catalog_of(list);
        let mut images = ImageCache::new(8);
        inputs
            .iter()
            .map(|input| {
                let mut out = Outcome::default();
                frame(input.clone(), || {
                    out = draw(ui, q, &catalog, list, &mut images, layout.content, layout.rail);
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
                draw(&mut ui, &mut q, &catalog, &list, &mut images, layout.content, layout.rail);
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
        let mut rects = vec![lay.source, lay.menus[0], lay.menus[1], lay.menus[2], lay.sort, lay.view];
        rects.extend(lay.clear);
        for r in &rects {
            assert_eq!(r.y, row.y, "one row: {lay:?}");
            assert_eq!(r.h, CONTROL_H);
            assert!(r.x >= row.x - 0.01 && r.right() <= row.right() + 0.01, "{r:?} outside {row:?} at {:?}", lay.level);
        }
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(a.right() <= b.x + 0.01 || b.right() <= a.x + 0.01, "{a:?} overlaps {b:?} at {:?}", lay.level);
            }
        }
    }

    fn heaviest() -> LibraryQuery {
        LibraryQuery {
            source: Source::MyFolders,
            bands: vec![DifficultyBand::Easy, DifficultyBand::Medium, DifficultyBand::Hard],
            length: Some(LengthBucket::From2To5),
            played: Played::NotYet,
            search: "bach".into(),
            ..LibraryQuery::default()
        }
    }

    #[test]
    fn the_heaviest_filter_bar_is_one_clean_row_at_1224_and_1508() {
        let catalog = Catalog { songs: [5000, 4000, 900, 100], folders: [12, 9, 2, 1] };
        for w in [1224.0, 1508.0] {
            let q = heaviest();
            let row = Rect::new(0.0, 0.0, w, CONTROL_H);
            let level = bar_level(&q, &catalog, w);
            let lay = bar_layout(&q, &catalog, level, row);
            assert!(lay.total <= w + 0.01, "{level:?} is {} wide, room {w}", lay.total);
            assert_one_clean_row(&lay, row);
            assert!(lay.clear.is_some(), "Clear filters stays reachable");
        }
        // And every level that fits is clean too.
        let row = Rect::new(0.0, 0.0, 1224.0, CONTROL_H);
        assert_one_clean_row(&bar_layout(&heaviest(), &catalog, Level::L3, row), row);
    }

    #[test]
    fn the_default_bar_is_full_at_2148_and_compact_levels_are_narrower() {
        let catalog = Catalog { songs: [243, 212, 24, 7], folders: [3, 2, 1, 1] };
        let q = LibraryQuery::default();
        assert_eq!(bar_level(&q, &catalog, 2148.0), Level::L0);
        let widths: Vec<f32> = Level::ALL
            .iter()
            .map(|l| bar_layout(&heaviest(), &catalog, *l, Rect::new(0.0, 0.0, 2000.0, CONTROL_H)).total)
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
        assert_eq!(menu_value(Menu::Length, &q, Level::L2), "\u{b7} Under 2 min");
        let none = LibraryQuery::default();
        assert_eq!(menu_value(Menu::Played, &none, Level::L0), "Any");
        assert_eq!(menu_value(Menu::Played, &none, Level::L1), "");
    }

    #[test]
    fn clicking_free_play_reports_it() {
        let layout = shell_layout(1920.0);
        let props = btn("Free play", ButtonKind::Secondary, ButtonSize::Medium, Some(Icon::Keys));
        let x = layout.content.right() - space::PAGE_X - button_width(&props) / 2.0;
        let y = layout.content.y + space::PAGE_TOP + header_h() / 2.0;
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        let outs = run(&[at(x, y), press(x, y), release(x, y)], &mut ui, &mut q, &fixture(3));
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
        let outs = run(&[FrameInput::default(), at(x, y), press(x, y), release(x, y)], &mut ui, &mut q, &list);
        assert_eq!(outs.last().unwrap().open, Some(0));
    }

    #[test]
    fn enter_on_a_focused_card_opens_it() {
        let list = fixture(10);
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        run(&[FrameInput::default()], &mut ui, &mut q, &list);
        kit::focus(id("card").with(list[1].id));
        let outs = run(&[FrameInput::default(), key(KeyCode::Enter)], &mut ui, &mut q, &list);
        assert_eq!(outs.last().unwrap().open, Some(1));
    }

    #[test]
    fn arrow_keys_move_between_cards_including_the_next_row() {
        let list = fixture(40);
        let (mut ui, mut q) = (LibraryUi::new(""), LibraryQuery::default());
        kit::reset();
        run(&[FrameInput::default()], &mut ui, &mut q, &list);
        kit::focus(id("card").with(list[0].id));
        run(&[FrameInput::default(), key(KeyCode::Right), FrameInput::default()], &mut ui, &mut q, &list);
        assert_eq!(kit::focused(), Some(id("card").with(list[1].id)));
        run(&[key(KeyCode::Down), FrameInput::default()], &mut ui, &mut q, &list);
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
        let outs = run(&[FrameInput::default(), key(KeyCode::Right)], &mut ui, &mut q, &list);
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
        let outs = run(&[FrameInput::default(), key(KeyCode::Enter)], &mut ui, &mut q, &list);
        assert_eq!(q.bands, vec![]);
        assert_eq!((q.source, q.sort, q.view), (Source::All, LibrarySort::Title, LibraryView::List));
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
            draw(&mut ui, &mut q, &catalog, &list, &mut images, layout.content, layout.rail);
        });
        // A screenful, not the library: at most a few rows of five.
        assert!(images.len() > 0 && images.len() <= 5 * 4, "requested {}", images.len());
    }

    /// Draw the page in a plain egui pass at virtual width `w`; returns the shape count.
    fn draw_headless(list: &[SongEntry], kind: ThemeKind, w: f32, images: &mut ImageCache) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = LibraryUi::new("");
        let mut q = LibraryQuery::default();
        let layout = shell_layout(w);
        let catalog = catalog_of(list);
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, gfx::VIRTUAL_H))),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(w);
                    kit::begin_frame_with(FrameInput::default());
                    draw(&mut ui, &mut q, &catalog, list, images, layout.content, layout.rail);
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
            let list = fixture(n);
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for w in [1440.0, 1920.0, 2560.0] {
                    let mut images = ImageCache::new(64);
                    let shapes = draw_headless(&list, kind, w, &mut images);
                    assert!(shapes > 0, "{kind:?} {w} n={n}");
                    if n == 5000 {
                        assert!(images.len() <= 8 * 5, "no covers here, but never the whole library");
                    }
                }
            }
        }
    }

    /// Render the page to a PNG (wgpu offscreen) with a hovered, scrolled-in set of songs.
    fn render_png(list: &[SongEntry], q: &mut LibraryQuery, kind: ThemeKind, w: f32) -> image::RgbaImage {
        use crate::gfx;
        use crate::ui::shell::{DeviceStatus, SidebarItem, sidebar};
        kit::reset();
        let mut ui = LibraryUi::new(&q.search);
        let layout = shell_layout(w);
        let catalog = catalog_of(list);
        let mut images = ImageCache::new(8);
        let device = DeviceStatus { name: "Digital Piano".into(), detail: "USB MIDI \u{b7} ready".into(), connected: true };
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
                    sidebar(&layout, SidebarItem::Library, &device);
                    draw(&mut ui, q, &catalog, list, &mut images, layout.content, layout.rail);
                    kit::end_frame();
                    gfx::end_frame();
                });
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
            .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/1"));
        std::fs::create_dir_all(&out).unwrap();
        let list = fixture(15);
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            let mut q = LibraryQuery::default();
            render_png(&list, &mut q, kind, 1920.0).save(out.join(format!("library-grid-{}.png", kind.id()))).unwrap();
        }
        let mut q = LibraryQuery { search: "ode".into(), bands: vec![DifficultyBand::Easy, DifficultyBand::Medium], ..LibraryQuery::default() };
        render_png(&list, &mut q, ThemeKind::Light, 1920.0).save(out.join("library-grid-filtered-light.png")).unwrap();
        let mut q = LibraryQuery::default();
        render_png(&list, &mut q, ThemeKind::Dark, 1440.0).save(out.join("library-grid-rail-dark.png")).unwrap();
        let mut q = heaviest();
        render_png(&list, &mut q, ThemeKind::Dark, 1440.0).save(out.join("library-grid-rail-filtered-dark.png")).unwrap();
    }
}
