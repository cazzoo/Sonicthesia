//! The Community page's layout and painting: header, tabs, search, sort, the rows of shared
//! songs and courses, and the footer. Pure of `Context`: it reads the list state and says what
//! the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{ItemRowView, ListBody, RowAction, Tab, header_pill, item_rows, list_body};
use super::list::{ListAction, ListState};
use crate::gfx::{draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_styled_ellipsized, ellipsize, text_width};
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button};
use crate::ui::kit::containers::{scroll_area_on, scroll_to};
use crate::ui::kit::display::{ChipTone, empty_state, nickname_avatar, paint_card, skeleton_row, star_rating, tone_color, tone_fill};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::images::paint_generated_cover;
use crate::ui::kit::interact::{interact, paint_focus_ring, pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::overlay::{FilterLook, FilterPick, MenuItem, MenuSpec, OverlayResult, Overlays, filter_select, filter_select_width};
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_width};
use crate::ui::kit::text_input::search_field;
use crate::ui::kit::WidgetId;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use community_proto::api::{Account, ItemSummary, Sort};

const TABS: [Tab; 3] = [Tab::Songs, Tab::Courses, Tab::Players];
const SORTS: [(Sort, &str); 2] = [(Sort::New, "Newest"), (Sort::Popular, "Most downloaded")];

const TITLE: &str = "Community";
const SUBTITLE: &str = "Songs and courses shared by players.";
const UNAVAILABLE_TITLE: &str = "Community isn't available in this build";
const UNAVAILABLE_BODY: &str = "This copy of the app has no Community server. Everything else works as usual.";
const OFFLINE_TITLE: &str = "Can't reach the server";
const OFFLINE_BODY: &str = "Check your connection. Songs you already downloaded are in the Library under Downloads.";
const EMPTY_TITLE: &str = "Nothing here yet.";

const CONTROL_H: f32 = size::CONTROL;
const BLOCK_GAP: f32 = space::S24;
const CONTROL_GAP: f32 = space::S16;
const PAGE_BOTTOM: f32 = 44.0;
const SEARCH_W: f32 = 460.0;
const SEARCH_W_RAIL: f32 = 340.0;
/// Tags show from this canvas width.
const WIDE_FROM: f32 = size::RAIL_BELOW_WIDTH;

const CARD_PAD: f32 = space::S16;
const ROW_H: f32 = 76.0;
const ROW_GAP: f32 = space::S8;
const ROW_PAD: f32 = space::S16;
const COL_GAP: f32 = 18.0;
const COVER: f32 = 52.0;
const UPLOADER_W: f32 = 190.0;
const TAGS_W: f32 = 230.0;
const STARS_W: f32 = 106.0;
const STAR_SIZE: f32 = 18.0;
const DOWNLOADS_W: f32 = 150.0;
const AVATAR_D: f32 = 44.0;
const TAG_H: f32 = 30.0;
const TAG_PAD: f32 = space::S12;
const TAG_GAP: f32 = 6.0;
const BANNER_H: f32 = 56.0;
/// Width the scroll area keeps for its scrollbar.
const SCROLL_GUTTER: f32 = 14.0;
const SKELETONS: usize = 4;
const SKELETON_H: f32 = 68.0;
const PILL_MAX_W: f32 = 300.0;
const PILL_H: f32 = CONTROL_H;
/// The kit avatar fits two wide initials from 44 px (as on the Song details board).
const PILL_AVATAR: f32 = 44.0;
const PILL_PAD_LEFT: f32 = 2.0;
const PILL_PAD_RIGHT: f32 = space::S16;
const UPLOADER_AVATAR: f32 = 44.0;

fn id(name: &str) -> WidgetId {
    WidgetId::new("community").with(name)
}

/// What the player chose this frame.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// The other tab was picked.
    pub tab: Option<Tab>,
    pub list: Option<ListAction>,
    /// The header pill, while signed out.
    pub sign_in: bool,
}

/// What the scene knows that the list does not.
pub struct Props<'a> {
    /// The build has a Community server.
    pub server: bool,
    /// The last list error, with whether it was "can't reach the server".
    pub error: Option<&'a (String, bool)>,
    pub contact: Option<&'a str>,
    pub account: Option<&'a Account>,
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct CommunityUi {
    pub overlays: Overlays,
    /// The item whose overflow menu is open.
    menu_item: Option<ItemSummary>,
}

// ---------------------------------------------------------------- layout

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageLayout {
    pub header: Rect,
    pub tabs: Option<Rect>,
    pub search: Option<Rect>,
    pub sort: Option<Rect>,
    /// The card (Songs, Courses) or the free area (Players).
    pub card: Rect,
    pub footer: Option<Rect>,
}

fn header_h() -> f32 {
    TextStyle::H1.spec().line_height + space::S4 + TextStyle::Small.spec().line_height
}

fn tab_labels() -> Vec<&'static str> {
    TABS.iter().map(|t| t.label()).collect()
}

fn sort_width() -> f32 {
    let widest = SORTS.iter().map(|s| s.1).max_by(|a, b| text_width(a, TextStyle::Small).total_cmp(&text_width(b, TextStyle::Small)));
    filter_select_width("Sort", &[widest.unwrap_or("")], FilterLook::Full)
}

pub fn page_layout(content: Rect, tab: Tab, body: &ListBody) -> PageLayout {
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let top = content.y + space::PAGE_TOP;
    let bottom = content.bottom() - PAGE_BOTTOM;
    let header = Rect::new(x, top, w, header_h());
    let controls_y = header.bottom() + BLOCK_GAP;
    if *body == ListBody::Unavailable {
        let card = Rect::new(x, controls_y, w, (bottom - controls_y).max(0.0));
        return PageLayout { header, tabs: None, search: None, sort: None, card, footer: None };
    }
    let tabs = Rect::new(x, controls_y, segmented_fit_width(&tab_labels(), false), CONTROL_H);
    let browsing = tab != Tab::Players;
    let search_w = if content.right() < WIDE_FROM { SEARCH_W_RAIL } else { SEARCH_W };
    let search = browsing.then(|| Rect::new(tabs.right() + CONTROL_GAP, controls_y, search_w, CONTROL_H));
    let sort = browsing.then(|| {
        let sw = sort_width();
        Rect::new(x + w - sw, controls_y, sw, CONTROL_H)
    });
    let body_y = controls_y + CONTROL_H + BLOCK_GAP;
    let footer = browsing.then(|| Rect::new(x, (bottom - CONTROL_H).max(body_y), w, CONTROL_H));
    let card_bottom = footer.map_or(bottom, |f| f.y - BLOCK_GAP);
    let card = Rect::new(x, body_y, w, (card_bottom - body_y).max(0.0));
    PageLayout { header, tabs: Some(tabs), search, sort, card, footer }
}

/// The parts of one row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowParts {
    pub cover: Rect,
    pub text: Rect,
    pub uploader: Rect,
    pub tags: Option<Rect>,
    pub stars: Rect,
    pub downloads: Rect,
    pub action: Rect,
    pub more: Rect,
}

/// The width of the action column: the widest of Download, Downloaded and Update.
fn action_w() -> f32 {
    [RowAction::Download, RowAction::Downloaded, RowAction::Update]
        .into_iter()
        .map(|a| match a {
            RowAction::Downloaded => downloaded_w(),
            a => button_width(&action_props(a)),
        })
        .fold(0.0, f32::max)
}

fn downloaded_w() -> f32 {
    2.0 * space::S12 + 18.0 + space::S8 + text_width("Downloaded", TextStyle::Small)
}

fn action_props(action: RowAction) -> ButtonProps<'static> {
    match action {
        RowAction::Update => ButtonProps { label: "Update", kind: ButtonKind::Secondary, size: ButtonSize::Small, icon: Some(Icon::Retry), ..ButtonProps::default() },
        _ => ButtonProps { label: "Download", kind: ButtonKind::Primary, size: ButtonSize::Small, icon: Some(Icon::Download), ..ButtonProps::default() },
    }
}

pub fn row_parts(row: Rect, wide: bool) -> RowParts {
    let mid = row.y + row.h / 2.0;
    let col = |right: f32, w: f32, h: f32| Rect::new(right - w, mid - h / 2.0, w, h);
    let more = col(row.right() - ROW_PAD, size::HIT_MIN, size::HIT_MIN);
    let action = col(more.x - COL_GAP, action_w(), size::HIT_MIN);
    let downloads = col(action.x - COL_GAP, DOWNLOADS_W, TextStyle::Small.spec().line_height);
    let stars = col(downloads.x - COL_GAP, STARS_W, STAR_SIZE);
    let (tags, tags_x) = if wide {
        let r = col(stars.x - COL_GAP, TAGS_W, TAG_H);
        (Some(r), r.x)
    } else {
        (None, stars.x)
    };
    let uploader = col(tags_x - COL_GAP, UPLOADER_W, AVATAR_D);
    let cover = Rect::new(row.x + ROW_PAD, mid - COVER / 2.0, COVER, COVER);
    let text_x = cover.right() + COL_GAP;
    let text = Rect::new(text_x, mid - 26.0, (uploader.x - COL_GAP - text_x).max(0.0), 52.0);
    RowParts { cover, text, uploader, tags, stars, downloads, action, more }
}

fn rows_height(n: usize) -> f32 {
    if n == 0 { 0.0 } else { n as f32 * ROW_H + (n - 1) as f32 * ROW_GAP }
}

/// The footer's parts: the rights contact, then Prev, "Page n" and Next on the right.
pub fn footer_parts(footer: Rect) -> (Rect, Rect, Rect, Rect) {
    let btn = |label| button_width(&ButtonProps { label, kind: ButtonKind::Secondary, ..ButtonProps::default() });
    let (prev_w, next_w) = (btn("Prev"), btn("Next"));
    let page_w = text_width("Page 99", TextStyle::BodyStrong);
    let next = Rect::new(footer.right() - next_w, footer.y, next_w, footer.h);
    let page = Rect::new(next.x - space::S16 - page_w, footer.y, page_w, footer.h);
    let prev = Rect::new(page.x - space::S16 - prev_w, footer.y, prev_w, footer.h);
    let contact = Rect::new(footer.x, footer.y, (prev.x - space::S24 - footer.x).max(0.0), footer.h);
    (contact, prev, page, next)
}

/// The account pill at the right of the header.
pub fn pill_rect(header: Rect, label: &str) -> Rect {
    let w = (PILL_PAD_LEFT + PILL_AVATAR + space::S8 + text_width(label, TextStyle::Small) + PILL_PAD_RIGHT).min(PILL_MAX_W);
    Rect::new(header.right() - w, header.y + (header.h - PILL_H) / 2.0, w, PILL_H)
}

// ---------------------------------------------------------------- drawing

/// Draw the page inside `content`. `players_body` draws the Players tab in the area it is given.
pub fn draw(
    ui: &mut CommunityUi,
    list: &mut ListState,
    tab: Tab,
    props: &Props,
    content: Rect,
    players_body: &mut dyn FnMut(Rect),
) -> Outcome {
    // An open menu takes Escape before the page does.
    ui.overlays.handle_escape();
    push_pointer_clip(content);
    let mut out = Outcome::default();
    let body = list_body(props.server, list.loaded, list.items.len(), props.error);
    let lay = page_layout(content, tab, &body);
    header(&lay, props, &mut out);
    controls(ui, list, tab, &lay, &mut out);
    if tab == Tab::Players && body != ListBody::Unavailable {
        players_body(lay.card);
    } else {
        let wide = content.right() >= WIDE_FROM;
        browse(ui, list, tab, &body, &lay, wide, &mut out);
        if let Some(footer) = lay.footer {
            footer_bar(list, props.contact, footer, &mut out);
        }
    }
    match ui.overlays.draw() {
        Some(OverlayResult::MenuChose(_)) => {
            if let Some(item) = ui.menu_item.take() {
                out.list = Some(ListAction::Report(item));
            }
        }
        Some(OverlayResult::MenuDismissed) => ui.menu_item = None,
        _ => {}
    }
    pop_pointer_clip();
    out
}

fn header(lay: &PageLayout, props: &Props, out: &mut Outcome) {
    let p = theme();
    let h = lay.header;
    let mut text_w = h.w;
    if props.server {
        let (label, signed_in) = header_pill(props.account);
        let rect = pill_rect(h, &label);
        text_w = (rect.x - space::S16 - h.x).max(0.0);
        let res = if signed_in { Default::default() } else { interact(id("account"), rect, true, true) };
        let fill = if res.hovered { c(p.surface_hover) } else { c(p.surface) };
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::FULL, fill);
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius::FULL, 1.0, c(p.border));
        let (cx, cy) = (rect.x + PILL_PAD_LEFT + PILL_AVATAR / 2.0, rect.y + rect.h / 2.0);
        if signed_in {
            nickname_avatar(cx, cy, PILL_AVATAR, &label, None);
        } else {
            draw_icon(Icon::Profile, cx, cy, 24.0, c(p.text_muted));
        }
        let tx = cx + PILL_AVATAR / 2.0 + space::S8;
        draw_styled_ellipsized(&label, tx, cy - TextStyle::Small.spec().line_height / 2.0, rect.right() - PILL_PAD_RIGHT - tx, TextStyle::Small, c(p.text));
        if res.focused {
            paint_focus_ring(rect, radius::FULL, c(p.bg));
        }
        out.sign_in |= res.clicked;
    }
    draw_styled_ellipsized(TITLE, h.x, h.y, text_w, TextStyle::H1, c(p.text));
    let sub_y = h.y + TextStyle::H1.spec().line_height + space::S4;
    draw_styled_ellipsized(SUBTITLE, h.x, sub_y, text_w, TextStyle::Small, c(p.text_muted));
}

fn controls(ui: &mut CommunityUi, list: &mut ListState, tab: Tab, lay: &PageLayout, out: &mut Outcome) {
    if let Some(r) = lay.tabs {
        let labels = tab_labels();
        let mut idx = TABS.iter().position(|t| *t == tab).unwrap_or(0);
        if segmented_fit(id("tabs"), r, &labels, &mut idx, false, true).clicked && TABS[idx] != tab {
            out.tab = Some(TABS[idx]);
        }
    }
    if let Some(r) = lay.search {
        list.search.set_placeholder(if tab == Tab::Courses { "Search shared courses" } else { "Search shared songs" });
        if search_field(id("search"), r, &mut list.search, true).clicked {
            out.list = Some(ListAction::Search);
        }
    }
    if let Some(r) = lay.sort {
        let current = SORTS.iter().position(|s| s.0 == list.sort).unwrap_or(0);
        let labels: Vec<&str> = SORTS.iter().map(|s| s.1).collect();
        let marked: Vec<bool> = (0..SORTS.len()).map(|i| i == current).collect();
        let pick = filter_select(id("sort"), r, "Sort", SORTS[current].1, false, &labels, &marked, false, FilterLook::Full, &mut ui.overlays, true);
        if let Some(FilterPick::Pick(k)) = pick
            && k != current
        {
            out.list = Some(ListAction::Sort(SORTS[k].0));
        }
    }
}

fn empty_body(tab: Tab, searching: bool) -> String {
    let what = if tab == Tab::Courses { "courses" } else { "songs" };
    if searching { format!("No shared {what} match these words.") } else { format!("Shared {what} show up here.") }
}

/// The card and what is in it: a state, or the rows.
fn browse(ui: &mut CommunityUi, list: &mut ListState, tab: Tab, body: &ListBody, lay: &PageLayout, wide: bool, out: &mut Outcome) {
    paint_card(lay.card, true);
    let state_id = id("state");
    match body {
        ListBody::Unavailable => {
            empty_state(state_id, lay.card, Icon::Lock, UNAVAILABLE_TITLE, UNAVAILABLE_BODY, None, None);
        }
        ListBody::Loading => loading(lay.card.inset(CARD_PAD)),
        ListBody::Offline => {
            if empty_state(state_id, lay.card, Icon::Warning, OFFLINE_TITLE, OFFLINE_BODY, Some("Retry"), None).primary {
                out.list = Some(ListAction::Retry);
            }
        }
        ListBody::Empty => {
            let text = empty_body(tab, !list.search.text.trim().is_empty());
            empty_state(state_id, lay.card, Icon::Search, EMPTY_TITLE, &text, None, None);
        }
        ListBody::Rows { banner } => rows(ui, list, banner.as_deref(), lay.card.inset(CARD_PAD), wide, out),
    }
}

fn loading(inner: Rect) {
    let p = theme();
    draw_styled("Loading...", inner.x, inner.y, TextStyle::Small, c(p.text_muted));
    const WIDTHS: [(f32, f32); SKELETONS] = [(0.5, 0.3), (0.35, 0.22), (0.6, 0.3), (0.42, 0.25)];
    let mut y = inner.y + TextStyle::Small.spec().line_height + space::S16;
    for widths in WIDTHS {
        let row = Rect::new(inner.x, y, inner.w, SKELETON_H);
        draw_rounded_rectangle(row.x, row.y, row.w, row.h, radius::CONTROL, c(p.surface_raised));
        skeleton_row(row.inset_xy(space::S12, 0.0), widths);
        y += SKELETON_H + space::S16;
    }
}

fn rows(ui: &mut CommunityUi, list: &mut ListState, banner: Option<&str>, inner: Rect, wide: bool, out: &mut Outcome) {
    let p = theme();
    let mut view = inner;
    if let Some(msg) = banner {
        let r = Rect::new(inner.x, inner.y, inner.w, BANNER_H);
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, tone_fill(ChipTone::Danger));
        let cy = r.y + r.h / 2.0;
        draw_icon(Icon::Warning, r.x + space::S20 + 12.0, cy, 24.0, tone_color(ChipTone::Danger));
        let tx = r.x + space::S20 + 24.0 + space::S12;
        draw_styled_ellipsized(msg, tx, cy - TextStyle::BodyStrong.spec().line_height / 2.0, r.right() - space::S20 - tx, TextStyle::BodyStrong, tone_color(ChipTone::Danger));
        let used = BANNER_H + ROW_GAP;
        view = Rect::new(inner.x, inner.y + used, inner.w, (inner.h - used).max(0.0));
    }
    let scroll_id = id("scroll");
    if std::mem::take(&mut list.scroll_top) {
        scroll_to(scroll_id, 0.0);
    }
    let views = item_rows(list);
    let content_h = rows_height(views.len());
    // Without a scrollbar the rows use the whole width.
    let w = if content_h > view.h { (view.w - SCROLL_GUTTER).max(0.0) } else { view.w };
    let items = &list.items;
    scroll_area_on(scroll_id, view, content_h, p.surface, |content| {
        for (i, row) in views.iter().enumerate() {
            let rect = Rect::new(content.x, content.y + i as f32 * (ROW_H + ROW_GAP), w, ROW_H);
            draw_row(ui, &items[i], row, rect, wide, out);
        }
    });
}

fn draw_row(ui: &mut CommunityUi, item: &ItemSummary, row: &ItemRowView, rect: Rect, wide: bool, out: &mut Outcome) {
    let p = theme();
    let parts = row_parts(rect, wide);
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, c(p.surface_raised));
    paint_generated_cover(parts.cover, radius::CONTROL, &row.id);

    let t = parts.text;
    draw_styled_ellipsized(&row.title, t.x, t.y, t.w, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(&row.subtitle, t.x, t.y + TextStyle::BodyStrong.spec().line_height, t.w, TextStyle::Small, c(p.text_muted));

    let u = parts.uploader;
    nickname_avatar(u.x + UPLOADER_AVATAR / 2.0, u.y + u.h / 2.0, UPLOADER_AVATAR, &row.uploader, None);
    let ux = u.x + UPLOADER_AVATAR + space::S8;
    let line = TextStyle::Small.spec().line_height;
    draw_styled_ellipsized(&row.uploader, ux, u.y + (u.h - line) / 2.0, (u.right() - ux).max(0.0), TextStyle::Small, c(p.text));

    if let Some(area) = parts.tags {
        tag_chips(&row.tags, area);
    }
    star_rating(parts.stars.x, parts.stars.y, STAR_SIZE, row.difficulty, 5);
    let d = parts.downloads;
    let shown = ellipsize(&row.downloads, TextStyle::Small, d.w);
    draw_styled(&shown, d.right() - text_width(&shown, TextStyle::Small), d.y, TextStyle::Small, c(p.text_muted));

    let act_id = id("action").with(row.id.as_str());
    let a = parts.action;
    match row.action {
        RowAction::Downloaded => downloaded_chip(Rect::new(a.right() - downloaded_w(), a.y, downloaded_w(), a.h)),
        action => {
            let props = action_props(action);
            let w = button_width(&props);
            if button(act_id, Rect::new(a.right() - w, a.y, w, a.h), &props).clicked {
                out.list = Some(ListAction::Download(item.clone()));
            }
        }
    }
    if icon_button(id("more").with(row.id.as_str()), parts.more, Icon::More, "More actions", ButtonKind::Ghost, true).clicked {
        ui.menu_item = Some(item.clone());
        ui.overlays.open_menu(MenuSpec { anchor: parts.more, items: vec![MenuItem::new("Report")] });
    }
}

fn tag_chips(tags: &[String], area: Rect) {
    let p = theme();
    let mut x = area.x;
    for tag in tags {
        let room = area.right() - x;
        if room < 2.0 * TAG_PAD + 24.0 {
            break;
        }
        let label = ellipsize(tag, TextStyle::Caption, room - 2.0 * TAG_PAD);
        let w = text_width(&label, TextStyle::Caption) + 2.0 * TAG_PAD;
        draw_rounded_rectangle(x, area.y, w, TAG_H, radius::CHIP, c(p.surface));
        draw_styled(&label, x + TAG_PAD, area.y + (TAG_H - TextStyle::Caption.spec().line_height) / 2.0, TextStyle::Caption, c(p.text));
        x += w + TAG_GAP;
    }
}

/// "Downloaded": a label, not a button.
fn downloaded_chip(r: Rect) {
    let tone = tone_color(ChipTone::Success);
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, tone_fill(ChipTone::Success));
    draw_icon(Icon::Check, r.x + space::S12 + 9.0, r.y + r.h / 2.0, 18.0, tone);
    let tx = r.x + space::S12 + 18.0 + space::S8;
    draw_styled("Downloaded", tx, r.y + (r.h - TextStyle::Small.spec().line_height) / 2.0, TextStyle::Small, tone);
}

fn footer_bar(list: &ListState, contact: Option<&str>, footer: Rect, out: &mut Outcome) {
    let p = theme();
    let (contact_r, prev, page, next) = footer_parts(footer);
    if let Some(contact) = contact {
        let line = TextStyle::Small.spec().line_height;
        draw_styled_ellipsized(&format!("Report a rights problem: {contact}"), contact_r.x, contact_r.y + (contact_r.h - line) / 2.0, contact_r.w, TextStyle::Small, c(p.text_muted));
    }
    let nav = |label, enabled| ButtonProps { label, kind: ButtonKind::Secondary, size: ButtonSize::Medium, enabled, ..ButtonProps::default() };
    if button(id("prev"), prev, &nav("Prev", list.page > 0)).clicked {
        out.list = Some(ListAction::Prev);
    }
    let label = format!("Page {}", list.page + 1);
    let line = TextStyle::BodyStrong.spec().line_height;
    let x = page.x + (page.w - text_width(&label, TextStyle::BodyStrong)) / 2.0;
    draw_styled(&label, x, page.y + (page.h - line) / 2.0, TextStyle::BodyStrong, c(p.text));
    if button(id("next"), next, &nav("Next", list.has_more)).clicked {
        out.list = Some(ListAction::Next);
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::Request;
    use crate::gfx::KeyCode;
    use crate::scene::community::list::Step;
    use crate::ui::kit::FrameInput;
    use crate::ui::kit::overlay::{MENU_MIN_W, menu_item_rects, menu_rect};
    use crate::ui::kit::testing::{frame, keys, press, release};
    use crate::ui::shell::shell_layout;
    use community_proto::api::{ItemKind, ListPage};
    use neothesia_core::design::studio::ThemeKind;
    use std::collections::HashMap;

    fn item(id: &str, title: &str, by: &str, version: u32) -> ItemSummary {
        ItemSummary {
            kind: ItemKind::Song,
            id: id.into(),
            title: title.into(),
            subtitle: "Claude Debussy".into(),
            difficulty: 4,
            tags: vec!["calm".into(), "romantic".into()],
            uploader: by.into(),
            downloads: 2418,
            uploaded_at: 0,
            version,
        }
    }

    fn course(id: &str, title: &str, subtitle: &str, by: &str, difficulty: u8, downloads: u64, version: u32) -> ItemSummary {
        ItemSummary {
            kind: ItemKind::Course,
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            difficulty,
            tags: vec![],
            uploader: by.into(),
            downloads,
            uploaded_at: 0,
            version,
        }
    }

    /// Three rows: Download, Downloaded and Update.
    fn list(kind: ItemKind) -> ListState {
        let mut l = ListState::new();
        l.kind = kind;
        let items = if kind == ItemKind::Song {
            vec![
                item("a", "Clair de Lune", "velvetkeys", 1),
                ItemSummary { difficulty: 2, downloads: 1936, ..item("b", "Gymnop\u{e9}die No. 1", "noteowl", 1) },
                ItemSummary { difficulty: 3, downloads: 1402, tags: vec!["ragtime".into()], ..item("c", "The Entertainer", "brassbird", 2) },
            ]
        } else {
            vec![
                course("a", "Five-finger warm-ups", "Six short lessons for both hands", "noteowl", 1, 1204, 1),
                course("b", "Reading the bass clef", "Left-hand notes, one at a time", "tidewater88", 2, 873, 1),
                course("c", "Ragtime rhythm", "Syncopation through The Entertainer", "brassbird", 3, 655, 2),
            ]
        };
        let page = ListPage { items, page: 0, has_more: true };
        l.apply_page(kind, page, HashMap::from([("b".to_string(), 1), ("c".to_string(), 1)]));
        l
    }

    fn account() -> Account {
        Account { nickname: "moonlit_keys".into(), public_key: "k".into() }
    }

    fn props<'a>(account: Option<&'a Account>, error: Option<&'a (String, bool)>) -> Props<'a> {
        Props { server: true, error, contact: Some("rights@community.example"), account }
    }

    fn content(window: f32) -> Rect {
        shell_layout(window).content
    }

    fn run_with(l: &mut ListState, ui: &mut CommunityUi, tab: Tab, p: &Props, input: FrameInput, window: f32) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(ui, l, tab, p, content(window), &mut |_| {}));
        out
    }

    fn click_at(l: &mut ListState, tab: Tab, p: &Props, (x, y): (f32, f32), window: f32) -> Outcome {
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        run_with(l, &mut ui, tab, p, FrameInput::default(), window);
        run_with(l, &mut ui, tab, p, press(x, y), window);
        let out = run_with(l, &mut ui, tab, p, release(x, y), window);
        crate::ui::kit::reset();
        out
    }

    fn mid(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn rows_of(l: &ListState, window: f32) -> Vec<RowParts> {
        let body = list_body(true, l.loaded, l.items.len(), None);
        let lay = page_layout(content(window), Tab::Songs, &body);
        let inner = lay.card.inset(CARD_PAD);
        (0..l.items.len())
            .map(|i| row_parts(Rect::new(inner.x, inner.y + i as f32 * (ROW_H + ROW_GAP), inner.w, ROW_H), window >= WIDE_FROM))
            .collect()
    }

    fn lay(window: f32, tab: Tab, body: &ListBody) -> PageLayout {
        page_layout(content(window), tab, body)
    }

    #[test]
    fn the_rows_fit_the_card_and_the_controls_are_44_px_or_more() {
        for w in [1920.0, 1440.0] {
            let l = list(ItemKind::Song);
            let layout = lay(w, Tab::Songs, &ListBody::Rows { banner: None });
            let inner = layout.card.inset(CARD_PAD);
            for parts in rows_of(&l, w) {
                assert_eq!(parts.tags.is_some(), w >= WIDE_FROM, "tags only when wide");
                for r in [parts.cover, parts.text, parts.uploader, parts.stars, parts.downloads, parts.action, parts.more] {
                    assert!(r.x >= inner.x && r.right() <= inner.right() + 0.01, "{w}: {r:?}");
                }
                assert!(parts.text.w > 160.0, "{w}: {:?}", parts.text);
                assert!(parts.action.h >= size::HIT_MIN && parts.more.h >= size::HIT_MIN && parts.more.w >= size::HIT_MIN);
                assert!(parts.cover.right() < parts.text.x && parts.text.right() < parts.uploader.x);
            }
            let footer = layout.footer.unwrap();
            assert!(footer.h >= size::HIT_MIN && footer.bottom() <= content(w).bottom());
            assert!(layout.card.bottom() < footer.y);
            let (contact, prev, page, next) = footer_parts(footer);
            assert!(contact.right() < prev.x && prev.right() < page.x && page.right() < next.x);
            assert!(next.right() <= footer.right() + 0.01);
        }
    }

    #[test]
    fn unavailable_has_no_tabs_search_or_footer() {
        let layout = lay(1920.0, Tab::Songs, &ListBody::Unavailable);
        assert!(layout.tabs.is_none() && layout.search.is_none() && layout.sort.is_none() && layout.footer.is_none());
        let with_tabs = lay(1920.0, Tab::Songs, &ListBody::Empty);
        assert!(with_tabs.tabs.is_some() && with_tabs.search.is_some() && with_tabs.sort.is_some());
        let players = lay(1920.0, Tab::Players, &ListBody::Empty);
        assert!(players.tabs.is_some() && players.search.is_none() && players.footer.is_none());

        // A click where the Courses tab would be does nothing.
        let would_be = with_tabs.tabs.unwrap();
        let courses = Rect::new(would_be.x + would_be.w / 2.0 - 10.0, would_be.y, 20.0, would_be.h);
        let p = Props { server: false, error: None, contact: None, account: None };
        let mut l = ListState::new();
        assert_eq!(click_at(&mut l, Tab::Songs, &p, mid(courses), 1920.0), Outcome::default());
        assert!(draw_headless(&mut l, Tab::Songs, &p, ThemeKind::Dark, 1920.0) > 10);
    }

    #[test]
    fn a_tab_click_reports_the_tab_and_switching_sends_one_list_request() {
        let mut l = list(ItemKind::Song);
        let acct = account();
        let p = props(Some(&acct), None);
        let tabs = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None }).tabs.unwrap();
        let courses = Rect::new(tabs.x + tabs.w / 2.0 - 10.0, tabs.y, 20.0, tabs.h);
        let out = click_at(&mut l, Tab::Songs, &p, mid(courses), 1920.0);
        assert_eq!(out, Outcome { tab: Some(Tab::Courses), ..Outcome::default() });
        let mut current = Tab::Songs;
        let requests = super::super::switch_tab(&mut current, &mut l, true, Tab::Courses);
        assert_eq!(current, Tab::Courses);
        assert_eq!(l.kind, ItemKind::Course);
        assert_eq!(requests.len(), 1);
        assert!(matches!(&requests[0], Request::List { kind: ItemKind::Course, .. }));
    }

    #[test]
    fn enter_in_the_search_field_asks_for_a_search_with_the_query() {
        let mut l = list(ItemKind::Song);
        let p = props(None, None);
        let search = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None }).search.unwrap();
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        let (x, y) = mid(search);
        run_with(&mut l, &mut ui, Tab::Songs, &p, FrameInput::default(), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, release(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, FrameInput { typed: "moon".into(), ..FrameInput::default() }, 1920.0);
        assert_eq!(l.search.text, "moon");
        let out = run_with(&mut l, &mut ui, Tab::Songs, &p, keys(&[KeyCode::Enter]), 1920.0);
        crate::ui::kit::reset();
        assert_eq!(out.list, Some(ListAction::Search));
        let Step::Send(requests) = l.act(ListAction::Search) else { panic!("search sends") };
        assert!(requests.iter().any(|r| matches!(r, Request::List { query, .. } if query.q.as_deref() == Some("moon"))));
    }

    #[test]
    fn a_download_click_sends_the_download_and_downloaded_rows_have_no_button() {
        let mut l = list(ItemKind::Song);
        let acct = account();
        let p = props(Some(&acct), None);
        let rows = rows_of(&l, 1920.0);
        let out = click_at(&mut l, Tab::Songs, &p, mid(rows[0].action), 1920.0);
        let Some(ListAction::Download(item)) = out.list else { panic!("download expected, got {out:?}") };
        assert_eq!(item.id, "a");
        let Step::Send(requests) = l.act(ListAction::Download(item)) else { panic!("download sends") };
        assert!(matches!(&requests[..], [Request::Download { id, version: 1, .. }] if id == "a"));
        // Downloaded is a label; Update downloads the newer version.
        assert_eq!(click_at(&mut l, Tab::Songs, &p, mid(rows[1].action), 1920.0), Outcome::default());
        let out = click_at(&mut l, Tab::Songs, &p, mid(rows[2].action), 1920.0);
        assert!(matches!(out.list, Some(ListAction::Download(i)) if i.id == "c" && i.version == 2));
    }

    #[test]
    fn report_in_the_overflow_menu_reports_that_item() {
        let mut l = list(ItemKind::Song);
        let acct = account();
        let p = props(Some(&acct), None);
        let more = rows_of(&l, 1920.0)[1].more;
        let (x, y) = mid(more);
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        run_with(&mut l, &mut ui, Tab::Songs, &p, FrameInput::default(), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, release(x, y), 1920.0);
        assert!(ui.overlays.is_open(), "the menu opened");
        let items = vec![MenuItem::new("Report")];
        let menu = menu_rect(more, &items, MENU_MIN_W);
        let (mx, my) = mid(menu_item_rects(menu, &items)[0]);
        run_with(&mut l, &mut ui, Tab::Songs, &p, FrameInput::default(), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(mx, my), 1920.0);
        let out = run_with(&mut l, &mut ui, Tab::Songs, &p, release(mx, my), 1920.0);
        crate::ui::kit::reset();
        assert!(matches!(&out.list, Some(ListAction::Report(i)) if i.id == "b"), "{out:?}");
    }

    #[test]
    fn retry_is_only_on_the_offline_state() {
        let offline = ("Can't reach the server".to_string(), true);
        let other = ("Too many requests, try again in a minute".to_string(), false);
        let body_offline = list_body(true, false, 0, Some(&offline));
        assert_eq!(body_offline, ListBody::Offline);
        let layout = lay(1920.0, Tab::Songs, &body_offline);
        let (retry, _) = crate::ui::kit::display::empty_button_rects(layout.card, OFFLINE_TITLE, OFFLINE_BODY, Some("Retry"), None);
        assert!(retry.h >= size::HIT_MIN);
        let mut l = ListState::new();
        let out = click_at(&mut l, Tab::Songs, &props(None, Some(&offline)), mid(retry), 1920.0);
        assert_eq!(out.list, Some(ListAction::Retry));

        // Another error is a banner above the rows: nothing there retries.
        let mut loaded = list(ItemKind::Song);
        let p = props(None, Some(&other));
        assert!(matches!(list_body(true, true, 3, Some(&other)), ListBody::Rows { banner: Some(_) }));
        assert_eq!(click_at(&mut loaded, Tab::Songs, &p, mid(retry), 1920.0).list, None);
        // Even with no rows to show.
        let mut empty = ListState::new();
        assert_eq!(click_at(&mut empty, Tab::Songs, &p, mid(retry), 1920.0).list, None);
    }

    #[test]
    fn prev_and_next_change_the_page_only_when_there_is_one() {
        let mut l = list(ItemKind::Song);
        let p = props(None, None);
        let (_, prev, _, next) = footer_parts(lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None }).footer.unwrap());
        // Page 1: Prev is disabled.
        assert_eq!(click_at(&mut l, Tab::Songs, &p, mid(prev), 1920.0).list, None);
        let out = click_at(&mut l, Tab::Songs, &p, mid(next), 1920.0);
        assert_eq!(out.list, Some(ListAction::Next));
        let Step::Send(requests) = l.act(ListAction::Next) else { panic!("next sends") };
        assert_eq!((l.page, requests.len()), (1, 1));
        assert!(matches!(&requests[0], Request::List { query, .. } if query.page == 1));
        l.has_more = false;
        assert_eq!(click_at(&mut l, Tab::Songs, &p, mid(next), 1920.0).list, None, "no Next on the last page");
        assert_eq!(click_at(&mut l, Tab::Songs, &p, mid(prev), 1920.0).list, Some(ListAction::Prev));
        let Step::Send(requests) = l.act(ListAction::Prev) else { panic!("prev sends") };
        assert_eq!((l.page, requests.len()), (0, 1));
    }

    #[test]
    fn choosing_the_other_sort_asks_for_it() {
        let mut l = list(ItemKind::Song);
        let p = props(None, None);
        let sort = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None }).sort.unwrap();
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        let (x, y) = mid(sort);
        run_with(&mut l, &mut ui, Tab::Songs, &p, FrameInput::default(), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, release(x, y), 1920.0);
        assert!(ui.overlays.is_open());
        run_with(&mut l, &mut ui, Tab::Songs, &p, keys(&[KeyCode::Down]), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, keys(&[KeyCode::Enter]), 1920.0);
        let out = run_with(&mut l, &mut ui, Tab::Songs, &p, FrameInput::default(), 1920.0);
        crate::ui::kit::reset();
        assert_eq!(out.list, Some(ListAction::Sort(Sort::Popular)));
        let Step::Send(requests) = l.act(ListAction::Sort(Sort::Popular)) else { panic!("sort sends") };
        assert_eq!((l.page, l.sort, requests.len()), (0, Sort::Popular, 2));
    }

    #[test]
    fn the_signed_out_pill_asks_to_sign_in() {
        let mut l = list(ItemKind::Song);
        let layout = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None });
        let pill = pill_rect(layout.header, "Sign in");
        let out = click_at(&mut l, Tab::Songs, &props(None, None), mid(pill), 1920.0);
        assert!(out.sign_in);
        let signed = account();
        let pill = pill_rect(layout.header, "moonlit_keys");
        assert!(!click_at(&mut l, Tab::Songs, &props(Some(&signed), None), mid(pill), 1920.0).sign_in);
    }

    fn draw_headless(l: &mut ListState, tab: Tab, p: &Props, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = CommunityUi::default();
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(window, gfx::VIRTUAL_H))),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(&mut ui, l, tab, p, content(window), &mut |_| {});
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                })
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        crate::ui::kit::reset();
        shapes
    }

    #[test]
    fn the_page_draws_in_every_theme_at_both_widths() {
        let offline = ("Can't reach the server".to_string(), true);
        let other = ("Too many requests, try again in a minute".to_string(), false);
        let signed = account();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for tab in [Tab::Songs, Tab::Courses] {
                    let mut l = list(if tab == Tab::Songs { ItemKind::Song } else { ItemKind::Course });
                    assert!(draw_headless(&mut l, tab, &props(Some(&signed), None), kind, w) > 80, "rows {kind:?} {w}");
                    assert!(draw_headless(&mut l, tab, &props(None, Some(&other)), kind, w) > 80, "banner {kind:?} {w}");
                    let mut fresh = ListState::new();
                    assert!(draw_headless(&mut fresh, tab, &props(None, None), kind, w) > 20, "loading {kind:?} {w}");
                    assert!(draw_headless(&mut fresh, tab, &props(None, Some(&offline)), kind, w) > 20, "offline {kind:?} {w}");
                    fresh.loaded = true;
                    assert!(draw_headless(&mut fresh, tab, &props(None, None), kind, w) > 20, "empty {kind:?} {w}");
                }
                let mut l = ListState::new();
                let none = Props { server: false, error: None, contact: None, account: None };
                assert!(draw_headless(&mut l, Tab::Songs, &none, kind, w) > 10, "unavailable {kind:?} {w}");
            }
        }
    }

    #[test]
    fn long_text_is_cut_to_its_column() {
        let mut l = list(ItemKind::Song);
        l.items[0].title = "A very long title ".repeat(5);
        l.items[0].subtitle = "A composer with a very long name ".repeat(4);
        l.items[0].uploader = "a_nickname_of_20_chrs".into();
        l.items[0].tags = vec!["t".repeat(120), "another very long tag".into()];
        let signed = Account { nickname: "a_nickname_of_20_chrs".into(), public_key: "k".into() };
        for w in [1920.0, 1440.0] {
            assert!(draw_headless(&mut l, Tab::Songs, &props(Some(&signed), None), ThemeKind::Dark, w) > 80);
        }
        let pill = pill_rect(lay(1920.0, Tab::Songs, &ListBody::Empty).header, &signed.nickname);
        assert!(pill.w <= PILL_MAX_W + 0.01);
    }

    fn render_png(l: &mut ListState, tab: Tab, p: &Props, kind: ThemeKind, window: f32) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let shell = shell_layout(window);
        let device = crate::ui::shell::DeviceStatus { name: "Digital Piano".into(), detail: "USB MIDI \u{b7} ready".into(), connected: true };
        let mut ui = CommunityUi::default();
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
                    crate::ui::shell::sidebar(&shell, crate::ui::shell::SidebarItem::Community, &device);
                    draw(&mut ui, l, tab, p, shell.content, &mut |_| {});
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::kit::reset();
        image
    }

    /// `COMMUNITY_PNG_DIR=/some/dir cargo test -p neothesia write_community_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_community_pngs() {
        let out = std::env::var_os("COMMUNITY_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set COMMUNITY_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let signed = account();
        let mut songs = list(ItemKind::Song);
        for (kind, name) in [
            (ThemeKind::Dark, "community-songs-dark.png"),
            (ThemeKind::Light, "community-songs-light.png"),
            (ThemeKind::HighContrast, "community-songs-high_contrast.png"),
        ] {
            render_png(&mut songs, Tab::Songs, &props(Some(&signed), None), kind, 1920.0).save(out.join(name)).unwrap();
        }
        let mut courses = list(ItemKind::Course);
        render_png(&mut courses, Tab::Courses, &props(Some(&signed), None), ThemeKind::HighContrast, 1440.0)
            .save(out.join("community-courses-rail-high_contrast.png"))
            .unwrap();
        let offline = ("Can't reach the server".to_string(), true);
        let mut empty = ListState::new();
        render_png(&mut empty, Tab::Songs, &props(Some(&signed), Some(&offline)), ThemeKind::Light, 1920.0)
            .save(out.join("community-offline-light.png"))
            .unwrap();
    }
}
