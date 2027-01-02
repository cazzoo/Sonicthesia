//! The Community page's layout and painting: header, tabs, search, sort, the rows of shared
//! songs and courses, and the footer. Pure of `Context`: it reads the list state and says what
//! the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{
    BestRowView, FeedRowView, ItemRowView, ListBody, RowAction, Tab, feed_rows, header_pill,
    item_rows, list_body, players_count, profile_view, quoted_query,
};
use super::kids_list::{KidsChip, KidsList};
use super::kids_view::{self, RowClick};
use super::list::{ListAction, ListState};
use super::nickname_form::NicknameForm;
use super::players::{PlayersAction, PlayersState, ProfileState, UNKNOWN_SONG};
use super::plugins::{kind_chip, row_line};
use super::share_form::ShareForm;
use super::space::SpaceState;
use super::space_view::{self, SpaceAction};
use super::{REPORT_REASONS, ReportForm};
use crate::gfx::{
    draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow, draw_styled,
    draw_styled_ellipsized, ellipsize, text_width, wrap_lines, wrap_parts,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, lerp,
};
use crate::ui::kit::containers::{scroll_area_on, scroll_to};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, ICON_PILL_H, card_shadow, chip, chip_width, empty_state, icon_pill,
    icon_pill_width, nickname_avatar, paint_card, skeleton_row, star_picker, star_rating,
    tone_color, tone_fill,
};
use crate::ui::kit::focus;
use crate::ui::kit::form::{FormModal, form_modal, form_modal_rect};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::images::paint_generated_cover;
use crate::ui::kit::interact::{interact, paint_focus_ring, pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::overlay::{
    DialogSpec, FilterLook, FilterPick, MenuItem, MenuSpec, OverlayResult, Overlays, filter_select,
    filter_select_width,
};
#[cfg(test)]
use crate::ui::kit::segmented::segmented_fit_rects;
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_width};
use crate::ui::kit::text_input::{search_field, search_field_width, text_field};
use crate::ui::kit::toggle::{Check, checkbox, radio_group};
use crate::ui::layout::Rect;
use crate::ui::shell::content_rect;
use crate::ui::theme::{c, theme, theme_kind};
use community_proto::api::{Account, ItemKind, ItemSummary, PlayerSummary, Sort};
use neothesia_core::design::studio::ThemeKind;

const TABS: [Tab; 6] = [
    Tab::Songs,
    Tab::Courses,
    Tab::ForKids,
    Tab::Plugins,
    Tab::Players,
    Tab::Space,
];
const SORTS: [(Sort, &str); 2] = [(Sort::New, "Newest"), (Sort::Popular, "Most downloaded")];

const TITLE: &str = "Community";
const SUBTITLE: &str = "Songs, courses and light plug-ins shared by players.";
const UNAVAILABLE_TITLE: &str = "Community isn't available in this build";
const UNAVAILABLE_BODY: &str =
    "This copy of the app has no Community server. Everything else works as usual.";
const OFFLINE_TITLE: &str = "Can't reach the server";
const OFFLINE_BODY: &str =
    "Check your connection. Songs you already downloaded are in the Library under Downloads.";
const EMPTY_TITLE: &str = "Nothing here yet.";
const KIDS_SUBTITLE: &str = "Games and courses made by other families, for children from age 3.";
const KIDS_OFFLINE_BODY: &str =
    "Check your connection. Games and courses you already added still play.";
const MAKE_ONE: &str = "Make one";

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
const TAG_H: f32 = 30.0;
const TAG_PAD: f32 = space::S12;
const TAG_GAP: f32 = 6.0;
const BANNER_H: f32 = 56.0;
/// Width the scroll area keeps for its scrollbar.
const SCROLL_GUTTER: f32 = 14.0;
const SKELETONS: usize = 4;
const SKELETON_H: f32 = 68.0;
const PILL_MAX_W: f32 = 300.0;
const PILL_H: f32 = size::HIT_MIN;
const PILL_AVATAR: f32 = 32.0;
const PILL_PAD_LEFT: f32 = (PILL_H - PILL_AVATAR) / 2.0;
const PILL_PAD_RIGHT: f32 = space::S16;
const UPLOADER_AVATAR: f32 = 32.0;

fn id(name: &str) -> WidgetId {
    WidgetId::new("community").with(name)
}

/// What the player chose this frame.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// The other tab was picked.
    pub tab: Option<Tab>,
    pub list: Option<ListAction>,
    /// A choice on the Players tab or the profile.
    pub players: Option<PlayersAction>,
    /// The header pill, while signed out.
    pub sign_in: bool,
    /// A choice on the "For kids" tab. Its search, sort, pages and retry come in `list`.
    pub kids: Option<KidsAction>,
    /// A choice on My space.
    pub space: Option<SpaceAction>,
}

/// What the player chose among the kids games and courses.
#[derive(Debug, Clone, PartialEq)]
pub enum KidsAction {
    Chip(KidsChip),
    Open(ItemSummary),
    /// Delete one's own, once confirmed.
    Delete(ItemSummary),
    MakeOne,
}

/// What the scene knows that the list does not.
pub struct Props<'a> {
    /// The build has a Community server.
    pub server: bool,
    /// The last list error, with whether it was "can't reach the server".
    pub error: Option<&'a (String, bool)>,
    pub contact: Option<&'a str>,
    pub account: Option<&'a Account>,
    /// Unix seconds, for "2 h ago" on the feed.
    pub now: i64,
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct CommunityUi {
    pub overlays: Overlays,
    /// The item whose overflow menu is open.
    menu_item: Option<ItemSummary>,
    /// The item whose removal is being confirmed.
    delete_item: Option<ItemSummary>,
    /// What My space shows.
    pub space: SpaceState,
}

// ---------------------------------------------------------------- layout

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageLayout {
    pub header: Rect,
    pub tabs: Option<Rect>,
    pub search: Option<Rect>,
    pub sort: Option<Rect>,
    /// "Make one", on "For kids".
    pub make: Option<Rect>,
    /// The filters, on "For kids".
    pub chips: Option<Rect>,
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
    let widest = SORTS
        .iter()
        .map(|s| s.1)
        .max_by(|a, b| text_width(a, TextStyle::Small).total_cmp(&text_width(b, TextStyle::Small)));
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
        return PageLayout {
            header,
            tabs: None,
            search: None,
            sort: None,
            make: None,
            chips: None,
            card,
            footer: None,
        };
    }
    let tabs_w = segmented_fit_width(&tab_labels(), false).min(w);
    let tabs = Rect::new(x, controls_y, tabs_w, CONTROL_H);
    let browsing = !matches!(tab, Tab::Players | Tab::Space);
    let kids = tab == Tab::ForKids;
    let placeholder = match tab {
        Tab::Courses => "Search shared courses",
        Tab::Songs => "Search shared songs",
        Tab::ForKids => "Search games and courses",
        Tab::Plugins => "Search shared plug-ins",
        Tab::Players => "Search players",
        Tab::Space => "",
    };
    let full_w = if content.right() < WIDE_FROM {
        SEARCH_W_RAIL
    } else {
        SEARCH_W
    };
    let right_edge = x + w;
    let min_w = search_field_width(placeholder);
    // At the end of the search's row: the sort, or "Make one" on "For kids" (whose sort
    // goes with its filters).
    let right_w = match tab {
        Tab::ForKids => Some(button_width(&make_props())),
        _ => browsing.then(sort_width),
    };
    let right_room = right_w.map_or(0.0, |r| r + CONTROL_GAP);
    // Beside the tabs when it fits there, narrowed if need be; else on a row of its own.
    let beside = right_edge - (tabs.right() + CONTROL_GAP) - right_room;
    let second_row = tab != Tab::Space && beside < min_w;
    // "Make one" stays at the end of the tabs' row whenever the tabs leave room for it.
    let make_on_tabs_row = kids && tabs_w + right_room <= w;
    let (search_x, search_y, room) = if second_row {
        let room = if make_on_tabs_row { w } else { w - right_room };
        (x, controls_y + CONTROL_H + CONTROL_GAP, room)
    } else {
        (tabs.right() + CONTROL_GAP, controls_y, beside)
    };
    let search_w = full_w.max(min_w).min(room.max(min_w));
    let search = (tab != Tab::Space).then(|| Rect::new(search_x, search_y, search_w, CONTROL_H));
    let right_y = if make_on_tabs_row {
        controls_y
    } else {
        search_y
    };
    let right = right_w.map(|rw| Rect::new(right_edge - rw, right_y, rw, CONTROL_H));
    let (mut sort, make) = if kids { (None, right) } else { (right, None) };
    let mut last = search_y + CONTROL_H;
    let mut chips = None;
    if kids {
        let sort_w = sort_width();
        let y = last + CONTROL_GAP;
        let beside = kids_view::chips_width() + CONTROL_GAP + sort_w <= w;
        let row = if beside { w - sort_w - CONTROL_GAP } else { w };
        let rects = kids_view::chip_rects(Rect::new(x, y, row, 0.0));
        let h = rects.last().map_or(0.0, |r| r.bottom() - y);
        chips = Some(Rect::new(x, y, row, h));
        let sort_y = if beside { y } else { y + h + CONTROL_GAP };
        let r = Rect::new(
            right_edge - sort_w,
            sort_y,
            sort_w,
            kids_view::chips_height(),
        );
        sort = Some(r);
        last = r.bottom().max(y + h);
    }
    let body_y = last + BLOCK_GAP;
    let footer = browsing.then(|| Rect::new(x, (bottom - CONTROL_H).max(body_y), w, CONTROL_H));
    let card_bottom = footer.map_or(bottom, |f| f.y - BLOCK_GAP);
    let card = Rect::new(x, body_y, w, (card_bottom - body_y).max(0.0));
    PageLayout {
        header,
        tabs: Some(tabs),
        search,
        sort,
        make,
        chips,
        card,
        footer,
    }
}

fn make_props() -> ButtonProps<'static> {
    ButtonProps {
        label: MAKE_ONE,
        kind: ButtonKind::Secondary,
        ..ButtonProps::default()
    }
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
    [
        RowAction::Download,
        RowAction::Downloaded,
        RowAction::Update,
    ]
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
        RowAction::Update => ButtonProps {
            label: "Update",
            kind: ButtonKind::Secondary,
            size: ButtonSize::Small,
            icon: Some(Icon::Retry),
            ..ButtonProps::default()
        },
        _ => ButtonProps {
            label: "Download",
            kind: ButtonKind::Primary,
            size: ButtonSize::Small,
            icon: Some(Icon::Download),
            ..ButtonProps::default()
        },
    }
}

pub fn row_parts(row: Rect, wide: bool) -> RowParts {
    let mid = row.y + row.h / 2.0;
    let col = |right: f32, w: f32, h: f32| Rect::new(right - w, mid - h / 2.0, w, h);
    let more = col(row.right() - ROW_PAD, size::HIT_MIN, size::HIT_MIN);
    let action = col(more.x - COL_GAP, action_w(), size::HIT_MIN);
    let downloads = col(
        action.x - COL_GAP,
        downloads_w(),
        TextStyle::Small.spec().line_height,
    );
    let stars = col(downloads.x - COL_GAP, STARS_W, STAR_SIZE);
    let (tags, tags_x) = if wide {
        let r = col(
            stars.x - COL_GAP,
            TAGS_W * neothesia_core::design::studio::text_scale(),
            TAG_H,
        );
        (Some(r), r.x)
    } else {
        (None, stars.x)
    };
    let uploader = col(tags_x - COL_GAP, UPLOADER_W, UPLOADER_AVATAR);
    let cover = Rect::new(row.x + ROW_PAD, mid - COVER / 2.0, COVER, COVER);
    let text_x = cover.right() + COL_GAP;
    let text = Rect::new(
        text_x,
        mid - text_h() / 2.0,
        (uploader.x - COL_GAP - text_x).max(0.0),
        text_h(),
    );
    RowParts {
        cover,
        text,
        uploader,
        tags,
        stars,
        downloads,
        action,
        more,
    }
}

/// A row holds its title over its subtitle at the active text size.
fn row_h() -> f32 {
    ROW_H.max(text_h() + 24.0)
}

fn text_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height + TextStyle::Small.spec().line_height
}

/// The downloads column grows with the text, so "2,418 downloads" stays whole.
fn downloads_w() -> f32 {
    DOWNLOADS_W * neothesia_core::design::studio::text_scale()
}

fn rows_height(n: usize) -> f32 {
    if n == 0 {
        0.0
    } else {
        n as f32 * row_h() + (n - 1) as f32 * ROW_GAP
    }
}

/// The footer's parts: the rights contact, then Prev, "Page n" and Next on the right.
pub fn footer_parts(footer: Rect) -> (Rect, Rect, Rect, Rect) {
    let btn = |label| {
        button_width(&ButtonProps {
            label,
            kind: ButtonKind::Secondary,
            ..ButtonProps::default()
        })
    };
    let (prev_w, next_w) = (btn("Prev"), btn("Next"));
    let page_w = text_width("Page 99", TextStyle::BodyStrong);
    let next = Rect::new(footer.right() - next_w, footer.y, next_w, footer.h);
    let page = Rect::new(next.x - space::S16 - page_w, footer.y, page_w, footer.h);
    let prev = Rect::new(page.x - space::S16 - prev_w, footer.y, prev_w, footer.h);
    let contact = Rect::new(
        footer.x,
        footer.y,
        (prev.x - space::S24 - footer.x).max(0.0),
        footer.h,
    );
    (contact, prev, page, next)
}

/// The account pill at the right of the header.
pub fn pill_rect(header: Rect, label: &str) -> Rect {
    let w = (PILL_PAD_LEFT
        + PILL_AVATAR
        + space::S8
        + text_width(label, TextStyle::Small)
        + PILL_PAD_RIGHT)
        .min(PILL_MAX_W);
    Rect::new(
        header.right() - w,
        header.y + (header.h - PILL_H) / 2.0,
        w,
        PILL_H,
    )
}

// ---------------------------------------------------------------- drawing

/// Draw the page inside `content`: the list of songs or courses, the Players tab, or a
/// player's profile (which replaces the header and tabs).
pub fn draw(
    ui: &mut CommunityUi,
    list: &mut ListState,
    players: &mut PlayersState,
    profile: &ProfileState,
    tab: Tab,
    props: &Props,
    content: Rect,
) -> Outcome {
    // An open menu takes Escape before the page does.
    ui.overlays.handle_escape();
    push_pointer_clip(content);
    let mut out = Outcome::default();
    let (loaded, items) = if tab == Tab::ForKids {
        (list.kids.loaded, list.kids.items.len())
    } else {
        (list.loaded, list.items.len())
    };
    let body = list_body(props.server, loaded, items, props.error);
    let players_tab = tab == Tab::Players && body != ListBody::Unavailable;
    if players_tab && profile.is_open() {
        profile_page(profile, props, content, &mut out);
    } else {
        let lay = page_layout(content, tab, &body);
        let space_tab = tab == Tab::Space && body != ListBody::Unavailable;
        if space_tab && ui.space.signed_in {
            space_view::header(&ui.space, lay.header, TITLE);
        } else {
            let subtitle = if tab == Tab::ForKids {
                KIDS_SUBTITLE
            } else {
                SUBTITLE
            };
            header(&lay, subtitle, props, &mut out);
        }
        controls(ui, list, players, tab, &lay, &mut out);
        if space_tab {
            let mut menu = ui.space.menu_sha.take();
            out.space = space_view::draw(&ui.space, &mut ui.overlays, &mut menu, lay.card);
            ui.space.menu_sha = menu;
        } else if players_tab {
            players_page(players, props, &lay, &mut out);
        } else {
            let wide = content.right() >= WIDE_FROM;
            let (page, has_more) = if tab == Tab::ForKids {
                kids_tab(ui, &mut list.kids, &body, &lay, props, &mut out);
                (list.kids.page, list.kids.has_more)
            } else {
                browse(ui, list, tab, &body, &lay, wide, &mut out);
                (list.page, list.has_more)
            };
            if let Some(footer) = lay.footer {
                footer_bar(page, has_more, props.contact, footer, &mut out);
            }
        }
    }
    let result = ui.overlays.draw();
    if tab == Tab::Space {
        if let Some(r) = &result {
            let action = space_view::overlay_result(&mut ui.space, &mut ui.overlays, r);
            out.space = action.or(out.space.take());
        }
        pop_pointer_clip();
        return out;
    }
    match result {
        Some(OverlayResult::MenuChose(_)) => {
            if let Some(item) = ui.menu_item.take() {
                if is_own_kids_pack(&item, props.account) {
                    ui.overlays.open_confirm(DialogSpec {
                        title: "Delete from Community?".into(),
                        body: "Others can no longer add it. Children who already have it keep \
                               it."
                        .into(),
                        primary: "Delete".into(),
                        secondary: Some("Cancel".into()),
                        danger: true,
                        icon: Some(Icon::Trash),
                    });
                    ui.delete_item = Some(item);
                } else {
                    out.list = Some(ListAction::Report(item));
                }
            }
        }
        Some(OverlayResult::DialogPrimary) => {
            out.kids = ui.delete_item.take().map(KidsAction::Delete);
        }
        Some(OverlayResult::DialogSecondary | OverlayResult::DialogDismissed) => {
            ui.delete_item = None;
        }
        Some(OverlayResult::MenuDismissed) => ui.menu_item = None,
        _ => {}
    }
    pop_pointer_clip();
    out
}

fn header(lay: &PageLayout, subtitle: &str, props: &Props, out: &mut Outcome) {
    let p = theme();
    let h = lay.header;
    let mut text_w = h.w;
    if props.server {
        let (label, signed_in) = header_pill(props.account);
        let rect = pill_rect(h, &label);
        text_w = (rect.x - space::S16 - h.x).max(0.0);
        let res = if signed_in {
            Default::default()
        } else {
            interact(id("account"), rect, true, true)
        };
        let fill = if res.hovered {
            c(p.surface_hover)
        } else {
            c(p.surface)
        };
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::FULL, fill);
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::FULL,
            1.0,
            c(p.border),
        );
        let (cx, cy) = (
            rect.x + PILL_PAD_LEFT + PILL_AVATAR / 2.0,
            rect.y + rect.h / 2.0,
        );
        if signed_in {
            nickname_avatar(cx, cy, PILL_AVATAR, &label, None);
        } else {
            draw_icon(Icon::Profile, cx, cy, 24.0, c(p.text_muted));
        }
        let tx = cx + PILL_AVATAR / 2.0 + space::S8;
        draw_styled_ellipsized(
            &label,
            tx,
            cy - TextStyle::Small.spec().line_height / 2.0,
            rect.right() - PILL_PAD_RIGHT - tx,
            TextStyle::Small,
            c(p.text),
        );
        if res.focused {
            paint_focus_ring(rect, radius::FULL, c(p.bg));
        }
        out.sign_in |= res.clicked;
    }
    draw_styled_ellipsized(TITLE, h.x, h.y, text_w, TextStyle::H1, c(p.text));
    let sub_y = h.y + TextStyle::H1.spec().line_height + space::S4;
    draw_styled_ellipsized(
        subtitle,
        h.x,
        sub_y,
        text_w,
        TextStyle::Small,
        c(p.text_muted),
    );
}

fn controls(
    ui: &mut CommunityUi,
    list: &mut ListState,
    players: &mut PlayersState,
    tab: Tab,
    lay: &PageLayout,
    out: &mut Outcome,
) {
    if let Some(r) = lay.tabs {
        let labels = tab_labels();
        let mut idx = TABS.iter().position(|t| *t == tab).unwrap_or(0);
        if segmented_fit(id("tabs"), r, &labels, &mut idx, false, true).clicked && TABS[idx] != tab
        {
            out.tab = Some(TABS[idx]);
        }
    }
    if let Some(r) = lay.search {
        if tab == Tab::Players {
            if search_field(id("players-search"), r, &mut players.search, true).clicked {
                out.players = Some(PlayersAction::Search(
                    players.search.text.trim().to_string(),
                ));
            }
        } else if tab == Tab::ForKids {
            if search_field(id("kids-search"), r, &mut list.kids.search, true).clicked {
                out.list = Some(ListAction::Search);
            }
        } else {
            list.search.set_placeholder(match tab {
                Tab::Courses => "Search shared courses",
                Tab::Plugins => "Search shared plug-ins",
                _ => "Search shared songs",
            });
            if search_field(id("search"), r, &mut list.search, true).clicked {
                out.list = Some(ListAction::Search);
            }
        }
    }
    if let Some(r) = lay.make
        && button(id("make"), r, &make_props()).clicked
    {
        out.kids = Some(KidsAction::MakeOne);
    }
    if let Some(r) = lay.chips
        && let Some(chip) = kids_view::chips(r, list.kids.chip)
    {
        out.kids = Some(KidsAction::Chip(chip));
    }
    let sort = if tab == Tab::ForKids {
        list.kids.sort
    } else {
        list.sort
    };
    if let Some(r) = lay.sort {
        let current = SORTS.iter().position(|s| s.0 == sort).unwrap_or(0);
        let labels: Vec<&str> = SORTS.iter().map(|s| s.1).collect();
        let marked: Vec<bool> = (0..SORTS.len()).map(|i| i == current).collect();
        let pick = filter_select(
            id("sort"),
            r,
            "Sort",
            SORTS[current].1,
            false,
            &labels,
            &marked,
            false,
            FilterLook::Full,
            &mut ui.overlays,
            true,
        );
        if let Some(FilterPick::Pick(k)) = pick
            && k != current
        {
            out.list = Some(ListAction::Sort(SORTS[k].0));
        }
    }
}

fn empty_body(tab: Tab, searching: bool) -> String {
    let what = match tab {
        Tab::Courses => "courses",
        Tab::Plugins => "light plug-ins",
        _ => "songs",
    };
    if searching {
        format!("No shared {what} match these words.")
    } else {
        format!("Shared {what} show up here.")
    }
}

/// The card and what is in it: a state, or the rows.
fn browse(
    ui: &mut CommunityUi,
    list: &mut ListState,
    tab: Tab,
    body: &ListBody,
    lay: &PageLayout,
    wide: bool,
    out: &mut Outcome,
) {
    paint_card(lay.card, true);
    let state_id = id("state");
    match body {
        ListBody::Unavailable => {
            empty_state(
                state_id,
                lay.card,
                Icon::Lock,
                crate::wording::here(
                    UNAVAILABLE_TITLE,
                    crate::community::server_url::NO_PAGE_SERVER,
                ),
                crate::wording::here(
                    UNAVAILABLE_BODY,
                    "Community needs a page served by a community server. Everything else works \
                     as usual.",
                ),
                None,
                None,
            );
        }
        ListBody::Loading => loading(lay.card.inset(CARD_PAD)),
        ListBody::Offline => {
            if empty_state(
                state_id,
                lay.card,
                Icon::Warning,
                OFFLINE_TITLE,
                OFFLINE_BODY,
                Some("Retry"),
                None,
            )
            .primary
            {
                out.list = Some(ListAction::Retry);
            }
        }
        ListBody::Empty => {
            let text = empty_body(tab, !list.search.text.trim().is_empty());
            empty_state(
                state_id,
                lay.card,
                Icon::Search,
                EMPTY_TITLE,
                &text,
                None,
                None,
            );
        }
        ListBody::Rows { banner } => rows(
            ui,
            list,
            banner.as_deref(),
            lay.card.inset(CARD_PAD),
            wide,
            out,
        ),
    }
}

/// Whether this is a kids pack of the signed-in player.
fn is_own_kids_pack(item: &ItemSummary, account: Option<&Account>) -> bool {
    item.kind == ItemKind::KidsPack && account.is_some_and(|a| a.nickname == item.uploader)
}

/// The card of the "For kids" tab.
fn kids_tab(
    ui: &mut CommunityUi,
    list: &mut KidsList,
    body: &ListBody,
    lay: &PageLayout,
    props: &Props,
    out: &mut Outcome,
) {
    paint_card(lay.card, true);
    let state_id = id("kids-state");
    match body {
        ListBody::Unavailable => {}
        ListBody::Loading => loading(lay.card.inset(CARD_PAD)),
        ListBody::Offline => {
            if empty_state(
                state_id,
                lay.card,
                Icon::Warning,
                OFFLINE_TITLE,
                KIDS_OFFLINE_BODY,
                Some("Retry"),
                None,
            )
            .primary
            {
                out.list = Some(ListAction::Retry);
            }
        }
        ListBody::Empty => {
            let narrowed = list.chip != KidsChip::All || !list.search.text.trim().is_empty();
            let text = if narrowed {
                "Nothing shared matches this yet."
            } else {
                "Games and courses shared by families show up here."
            };
            if empty_state(
                state_id,
                lay.card,
                Icon::Search,
                EMPTY_TITLE,
                text,
                Some(MAKE_ONE),
                None,
            )
            .primary
            {
                out.kids = Some(KidsAction::MakeOne);
            }
        }
        ListBody::Rows { banner } => {
            let mut view = lay.card.inset(CARD_PAD);
            if let Some(msg) = banner {
                danger_banner(Rect::new(view.x, view.y, view.w, BANNER_H), msg);
                let used = BANNER_H + ROW_GAP;
                view = Rect::new(view.x, view.y + used, view.w, (view.h - used).max(0.0));
            }
            match kids_view::rows(list, view) {
                Some(RowClick::Open(item)) => out.kids = Some(KidsAction::Open(item)),
                Some(RowClick::More(item, anchor)) => {
                    let entry = if is_own_kids_pack(&item, props.account) {
                        MenuItem::new("Delete").danger()
                    } else {
                        MenuItem::new("Report")
                    };
                    ui.menu_item = Some(item);
                    ui.overlays.open_menu(MenuSpec {
                        anchor,
                        items: vec![entry],
                    });
                }
                None => {}
            }
        }
    }
}

fn loading(inner: Rect) {
    let p = theme();
    draw_styled(
        "Loading...",
        inner.x,
        inner.y,
        TextStyle::Small,
        c(p.text_muted),
    );
    const WIDTHS: [(f32, f32); SKELETONS] = [(0.5, 0.3), (0.35, 0.22), (0.6, 0.3), (0.42, 0.25)];
    let mut y = inner.y + TextStyle::Small.spec().line_height + space::S16;
    for widths in WIDTHS {
        let row = Rect::new(inner.x, y, inner.w, SKELETON_H);
        draw_rounded_rectangle(
            row.x,
            row.y,
            row.w,
            row.h,
            radius::CONTROL,
            c(p.surface_raised),
        );
        skeleton_row(row.inset_xy(space::S12, 0.0), widths);
        y += SKELETON_H + space::S16;
    }
}

/// An inline danger banner above rows that are already loaded.
fn danger_banner(r: Rect, msg: &str) {
    draw_rounded_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        radius::CONTROL,
        tone_fill(ChipTone::Danger),
    );
    let cy = r.y + r.h / 2.0;
    draw_icon(
        Icon::Warning,
        r.x + space::S20 + 12.0,
        cy,
        24.0,
        tone_color(ChipTone::Danger),
    );
    let tx = r.x + space::S20 + 24.0 + space::S12;
    draw_styled_ellipsized(
        msg,
        tx,
        cy - TextStyle::BodyStrong.spec().line_height / 2.0,
        r.right() - space::S20 - tx,
        TextStyle::BodyStrong,
        tone_color(ChipTone::Danger),
    );
}

fn rows(
    ui: &mut CommunityUi,
    list: &mut ListState,
    banner: Option<&str>,
    inner: Rect,
    wide: bool,
    out: &mut Outcome,
) {
    let p = theme();
    let mut view = inner;
    if let Some(msg) = banner {
        danger_banner(Rect::new(inner.x, inner.y, inner.w, BANNER_H), msg);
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
    let w = if content_h > view.h {
        (view.w - SCROLL_GUTTER).max(0.0)
    } else {
        view.w
    };
    let items = &list.items;
    let plugins = list.kind == ItemKind::LightPlugin;
    scroll_area_on(scroll_id, view, content_h, p.surface, |content| {
        for (i, row) in views.iter().enumerate() {
            let rect = Rect::new(
                content.x,
                content.y + i as f32 * (row_h() + ROW_GAP),
                w,
                row_h(),
            );
            if plugins {
                plugin_row(ui, &items[i], row, rect, out);
            } else {
                draw_row(ui, &items[i], row, rect, wide, out);
            }
        }
    });
}

fn draw_row(
    ui: &mut CommunityUi,
    item: &ItemSummary,
    row: &ItemRowView,
    rect: Rect,
    wide: bool,
    out: &mut Outcome,
) {
    let p = theme();
    let parts = row_parts(rect, wide);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    paint_generated_cover(parts.cover, radius::CONTROL, &row.id);

    let t = parts.text;
    draw_styled_ellipsized(&row.title, t.x, t.y, t.w, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(
        &row.subtitle,
        t.x,
        t.y + TextStyle::BodyStrong.spec().line_height,
        t.w,
        TextStyle::Small,
        c(p.text_muted),
    );

    let u = parts.uploader;
    nickname_avatar(
        u.x + UPLOADER_AVATAR / 2.0,
        u.y + u.h / 2.0,
        UPLOADER_AVATAR,
        &row.uploader,
        None,
    );
    let ux = u.x + UPLOADER_AVATAR + space::S8;
    let line = TextStyle::Small.spec().line_height;
    draw_styled_ellipsized(
        &row.uploader,
        ux,
        u.y + (u.h - line) / 2.0,
        (u.right() - ux).max(0.0),
        TextStyle::Small,
        c(p.text),
    );

    if let Some(area) = parts.tags {
        tag_chips(&row.tags, area);
    }
    star_rating(parts.stars.x, parts.stars.y, STAR_SIZE, row.difficulty, 5);
    let d = parts.downloads;
    let shown = ellipsize(&row.downloads, TextStyle::Small, d.w);
    draw_styled(
        &shown,
        d.right() - text_width(&shown, TextStyle::Small),
        d.y,
        TextStyle::Small,
        c(p.text_muted),
    );

    let act_id = id("action").with(row.id.as_str());
    let a = parts.action;
    match row.action {
        RowAction::Downloaded => done_chip(
            Rect::new(a.right() - downloaded_w(), a.y, downloaded_w(), a.h),
            "Downloaded",
        ),
        action => {
            let props = action_props(action);
            let w = button_width(&props);
            if button(act_id, Rect::new(a.right() - w, a.y, w, a.h), &props).clicked {
                out.list = Some(ListAction::Download(item.clone()));
            }
        }
    }
    more_button(ui, item, parts.more);
}

/// The "..." of a row, with Report in its menu.
fn more_button(ui: &mut CommunityUi, item: &ItemSummary, rect: Rect) {
    if icon_button(
        id("more").with(item.id.as_str()),
        rect,
        Icon::More,
        "More actions",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        ui.menu_item = Some(item.clone());
        ui.overlays.open_menu(MenuSpec {
            anchor: rect,
            items: vec![MenuItem::new("Report")],
        });
    }
}

/// The parts of a light plug-in's row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PluginRowParts {
    pub text: Rect,
    /// The right edge and middle of the Blocks or Code chip.
    pub chip: (f32, f32),
    pub action: Rect,
    pub more: Rect,
}

fn added_w() -> f32 {
    2.0 * space::S12 + 18.0 + space::S8 + text_width("Added", TextStyle::Small)
}

fn plugin_action_props(action: RowAction) -> ButtonProps<'static> {
    let update = action == RowAction::Update;
    ButtonProps {
        label: if update { "Update" } else { "Add" },
        kind: ButtonKind::Secondary,
        size: ButtonSize::Small,
        icon: update.then_some(Icon::Retry),
        ..ButtonProps::default()
    }
}

pub fn plugin_row_parts(row: Rect) -> PluginRowParts {
    let mid = row.y + row.h / 2.0;
    let col = |right: f32, w: f32, h: f32| Rect::new(right - w, mid - h / 2.0, w, h);
    let more = col(row.right() - ROW_PAD, size::HIT_MIN, size::HIT_MIN);
    let action_w = button_width(&plugin_action_props(RowAction::Update)).max(added_w());
    let action = col(more.x - COL_GAP, action_w, size::HIT_MIN);
    let chip_right = action.x - COL_GAP;
    let chip_w = chip_width("Guided", false).max(chip_width("Code", false));
    let text_x = row.x + space::S20;
    PluginRowParts {
        text: Rect::new(
            text_x,
            mid - text_h() / 2.0,
            (chip_right - chip_w - COL_GAP - text_x).max(0.0),
            text_h(),
        ),
        chip: (chip_right, mid),
        action,
        more,
    }
}

fn plugin_row(
    ui: &mut CommunityUi,
    item: &ItemSummary,
    row: &ItemRowView,
    rect: Rect,
    out: &mut Outcome,
) {
    let p = theme();
    let parts = plugin_row_parts(rect);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    let t = parts.text;
    draw_styled_ellipsized(&row.title, t.x, t.y, t.w, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(
        &row_line(item),
        t.x,
        t.y + TextStyle::BodyStrong.spec().line_height,
        t.w,
        TextStyle::Small,
        c(p.text_muted),
    );
    if let Some((label, tone)) = kind_chip(&item.tags) {
        let w = chip_width(label, false);
        chip(
            (parts.chip.0 - w, parts.chip.1 - CHIP_H / 2.0),
            label,
            tone,
            false,
        );
    }
    let a = parts.action;
    match row.action {
        RowAction::Downloaded => done_chip(
            Rect::new(a.right() - added_w(), a.y, added_w(), a.h),
            "Added",
        ),
        action => {
            let props = plugin_action_props(action);
            let w = button_width(&props);
            let act = id("action").with(row.id.as_str());
            if button(act, Rect::new(a.right() - w, a.y, w, a.h), &props).clicked {
                out.list = Some(ListAction::Download(item.clone()));
            }
        }
    }
    more_button(ui, item, parts.more);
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
        draw_styled(
            &label,
            x + TAG_PAD,
            area.y + (TAG_H - TextStyle::Caption.spec().line_height) / 2.0,
            TextStyle::Caption,
            c(p.text),
        );
        x += w + TAG_GAP;
    }
}

/// "Downloaded" or "Added": a label, not a button.
fn done_chip(r: Rect, label: &str) {
    let tone = tone_color(ChipTone::Success);
    draw_rounded_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        radius::CONTROL,
        tone_fill(ChipTone::Success),
    );
    draw_icon(
        Icon::Check,
        r.x + space::S12 + 9.0,
        r.y + r.h / 2.0,
        18.0,
        tone,
    );
    let tx = r.x + space::S12 + 18.0 + space::S8;
    draw_styled(
        label,
        tx,
        r.y + (r.h - TextStyle::Small.spec().line_height) / 2.0,
        TextStyle::Small,
        tone,
    );
}

fn footer_bar(number: u32, has_more: bool, contact: Option<&str>, footer: Rect, out: &mut Outcome) {
    let p = theme();
    let (contact_r, prev, page, next) = footer_parts(footer);
    if let Some(contact) = contact {
        let line = TextStyle::Small.spec().line_height;
        draw_styled_ellipsized(
            &format!("Report a rights problem: {contact}"),
            contact_r.x,
            contact_r.y + (contact_r.h - line) / 2.0,
            contact_r.w,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    let nav = |label, enabled| ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        enabled,
        ..ButtonProps::default()
    };
    if button(id("prev"), prev, &nav("Prev", number > 0)).clicked {
        out.list = Some(ListAction::Prev);
    }
    let label = format!("Page {}", number + 1);
    let line = TextStyle::BodyStrong.spec().line_height;
    let x = page.x + (page.w - text_width(&label, TextStyle::BodyStrong)) / 2.0;
    draw_styled(
        &label,
        x,
        page.y + (page.h - line) / 2.0,
        TextStyle::BodyStrong,
        c(p.text),
    );
    if button(id("next"), next, &nav("Next", has_more)).clicked {
        out.list = Some(ListAction::Next);
    }
}

// ---------------------------------------------------------------- players tab

pub const EMPTY_FOLLOWING: &str =
    "You don't follow anyone yet. Search for a player to follow them.";
pub const EMPTY_FEED: &str = "Nothing yet. Scores from people you follow show here.";
pub const NO_PLAYERS: &str = "No players found.";
const PLAYERS_HINT: &str = "Open a player to see their level, streak and best songs. Following someone adds them to the Following board on every song.";
/// Rows of a search the card lists.
const MAX_RESULTS: usize = 20;
const PLAYER_ROW_H: f32 = 68.0;
const PLAYER_ROW_GAP: f32 = space::S8;
const PLAYER_ROW_PAD: f32 = space::S16;
const PLAYER_AVATAR: f32 = 40.0;
const FEED_AVATAR: f32 = 36.0;
const FEED_PAD_Y: f32 = space::S12;
const FEED_LINES: usize = 3;
const NAME_GAP: f32 = space::S12;
const CARD_HEAD_GAP: f32 = space::S16;

/// What a card of the Players tab shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardBody {
    Loading,
    /// The request failed: the banner says so, the card says nothing.
    Unknown,
    Empty,
    Rows,
}

pub fn card_body(loaded: bool, rows: usize, failed: bool) -> CardBody {
    match (loaded, rows) {
        (_, n) if n > 0 => CardBody::Rows,
        (false, _) if failed => CardBody::Unknown,
        (false, _) => CardBody::Loading,
        _ => CardBody::Empty,
    }
}

/// The parts of one card of the Players tab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardParts {
    pub card: Rect,
    /// The title line.
    pub head: Rect,
    pub body: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayersLayout {
    pub banner: Option<Rect>,
    pub following: CardParts,
    pub search: CardParts,
    pub feed: CardParts,
}

/// Three equal cards side by side in `area`, under an error banner when there is one.
pub fn players_layout(area: Rect, banner: bool) -> PlayersLayout {
    let off = if banner { BANNER_H + space::S16 } else { 0.0 };
    let rest = Rect::new(area.x, area.y + off, area.w, (area.h - off).max(0.0));
    let cols = rest.columns(&[1.0, 1.0, 1.0], space::CARD_GAP);
    let parts = |card: Rect| {
        let inner = card.inset(space::CARD_PAD);
        let head = Rect::new(inner.x, inner.y, inner.w, head_h(inner.w));
        let top = head.bottom() + CARD_HEAD_GAP;
        CardParts {
            card,
            head,
            body: Rect::new(inner.x, top, inner.w, (inner.bottom() - top).max(0.0)),
        }
    };
    PlayersLayout {
        banner: banner.then(|| Rect::new(area.x, area.y, area.w, BANNER_H)),
        following: parts(cols[0]),
        search: parts(cols[1]),
        feed: parts(cols[2]),
    }
}

fn follow_props(followed: bool, size: ButtonSize) -> ButtonProps<'static> {
    if followed {
        ButtonProps {
            label: "Following",
            kind: ButtonKind::Secondary,
            size,
            icon: Some(Icon::Check),
            ..ButtonProps::default()
        }
    } else {
        ButtonProps {
            label: "Follow",
            kind: ButtonKind::Primary,
            size,
            icon: Some(Icon::Plus),
            ..ButtonProps::default()
        }
    }
}

/// Below this row width the Follow buttons drop their icons, so a nickname keeps its room.
const COMPACT_ROW_W: f32 = 420.0;

fn row_follow_props(followed: bool, row_w: f32) -> ButtonProps<'static> {
    let props = follow_props(followed, ButtonSize::Small);
    if row_w < COMPACT_ROW_W {
        ButtonProps {
            icon: None,
            ..props
        }
    } else {
        props
    }
}

/// The parts of one Following or search row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerRowParts {
    pub avatar: (f32, f32),
    pub name: Rect,
    pub button: Rect,
    /// What a click opens the profile from: the row without the button.
    pub hit: Rect,
}

pub fn player_row_parts(row: Rect, followed: bool) -> PlayerRowParts {
    let mid = row.y + row.h / 2.0;
    let h = ButtonSize::Small.height();
    let w = |f| button_width(&row_follow_props(f, row.w));
    let button = Rect::new(
        row.right() - PLAYER_ROW_PAD - w(followed),
        mid - h / 2.0,
        w(followed),
        h,
    );
    let name_x = row.x + PLAYER_ROW_PAD + PLAYER_AVATAR + NAME_GAP;
    let widest = w(true).max(w(false));
    let line = TextStyle::BodyStrong.spec().line_height;
    let name_w = (row.right() - PLAYER_ROW_PAD - widest - NAME_GAP - name_x).max(0.0);
    PlayerRowParts {
        avatar: (row.x + PLAYER_ROW_PAD + PLAYER_AVATAR / 2.0, mid),
        name: Rect::new(name_x, mid - line / 2.0, name_w, line),
        button,
        hit: Rect::new(row.x, row.y, (button.x - space::S8 - row.x).max(0.0), row.h),
    }
}

fn feed_text_w(body_w: f32) -> f32 {
    (body_w - FEED_AVATAR - NAME_GAP).max(0.0)
}

/// The wrapped lines and the height of every feed row at `body_w`.
pub fn feed_row_layout(rows: &[FeedRowView], body_w: f32) -> Vec<(f32, Vec<String>)> {
    let (line, meta) = (
        TextStyle::Small.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    rows.iter()
        .map(|r| {
            let lines = wrap_lines(
                &r.line,
                TextStyle::Small,
                feed_text_w(body_w),
                Some(FEED_LINES),
            );
            (
                2.0 * FEED_PAD_Y
                    + lines.len() as f32 * line
                    + feed_meta_lines(&r.meta, body_w).len() as f32 * meta,
                lines,
            )
        })
        .collect()
}

/// "Rank #7 at the time · yesterday" breaks at its dot when it does not fit one line.
fn feed_meta_lines(meta: &str, body_w: f32) -> Vec<String> {
    wrap_parts(meta, TextStyle::Caption, feed_text_w(body_w), 2)
}

/// The card titles, and whether a title has a count or a query at its right.
const CARD_TITLES: [(&str, bool); 3] = [
    ("Following", true),
    ("Search results", true),
    ("From people you follow", false),
];

/// How a card title sits in `w`: its lines, and whether its right-hand label goes on a line of
/// its own because the two do not fit side by side.
fn head_plan(title: &str, has_right: bool, w: f32) -> (Vec<String>, bool) {
    let lines = wrap_lines(title, TextStyle::H2, w, None);
    let first = lines.first().map_or(0.0, |l| text_width(l, TextStyle::H2));
    let stacked = has_right && first + space::S12 + text_width("99 players", TextStyle::Small) > w;
    (lines, stacked)
}

/// The three cards share one head height: the tallest title, plus a line for a label that moved.
fn head_h(w: f32) -> f32 {
    CARD_TITLES
        .iter()
        .map(|(t, r)| {
            let (lines, stacked) = head_plan(t, *r, w);
            lines.len() as f32 * TextStyle::H2.spec().line_height
                + if stacked {
                    TextStyle::Small.spec().line_height
                } else {
                    0.0
                }
        })
        .fold(0.0, f32::max)
}

fn card_head(parts: &CardParts, title: &str, right: Option<&str>) {
    let p = theme();
    let h = parts.head;
    let (lines, stacked) = head_plan(title, right.is_some(), h.w);
    let line = TextStyle::H2.spec().line_height;
    for (i, l) in lines.iter().enumerate() {
        draw_styled(l, h.x, h.y + i as f32 * line, TextStyle::H2, c(p.text));
    }
    if let Some(r) = right {
        let small = TextStyle::Small.spec().line_height;
        if stacked {
            draw_styled_ellipsized(
                r,
                h.x,
                h.y + lines.len() as f32 * line,
                h.w,
                TextStyle::Small,
                c(p.text_muted),
            );
        } else {
            let first = lines.first().map_or(0.0, |l| text_width(l, TextStyle::H2));
            let r = ellipsize(r, TextStyle::Small, (h.w - first - space::S12).max(0.0));
            let w = text_width(&r, TextStyle::Small);
            draw_styled(
                &r,
                h.right() - w,
                h.y + (line - small) / 2.0,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
    }
}

/// A short sentence in the card body.
fn card_note(text: &str, body: Rect) {
    let p = theme();
    for (i, line) in wrap_lines(text, TextStyle::Small, body.w, None)
        .iter()
        .enumerate()
    {
        draw_styled(
            line,
            body.x,
            body.y + i as f32 * TextStyle::Small.spec().line_height,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
}

fn players_page(players: &PlayersState, props: &Props, lay: &PageLayout, out: &mut Outcome) {
    let failed = players.error.is_some();
    let pl = players_layout(lay.card, failed);
    if let (Some(r), Some(msg)) = (pl.banner, players.error.as_deref()) {
        danger_banner(r, msg);
    }
    let signed_in = props.account.is_some();

    let following = players.following.as_deref().unwrap_or(&[]);
    paint_card(pl.following.card, true);
    card_head(
        &pl.following,
        "Following",
        players
            .following
            .as_ref()
            .map(|f| players_count(f.len()))
            .as_deref(),
    );
    let state = card_body(
        players.following.is_some(),
        following.len(),
        failed || players.following_failed,
    );
    people_body(
        "following",
        &pl.following,
        state,
        following,
        EMPTY_FOLLOWING,
        None,
        signed_in,
        out,
    );

    let results = &players.results[..players.results.len().min(MAX_RESULTS)];
    paint_card(pl.search.card, true);
    card_head(
        &pl.search,
        "Search results",
        quoted_query(&players.query).as_deref(),
    );
    let state = card_body(players.loaded, results.len(), failed);
    people_body(
        "search",
        &pl.search,
        state,
        results,
        NO_PLAYERS,
        Some(PLAYERS_HINT),
        signed_in,
        out,
    );

    paint_card(pl.feed.card, true);
    card_head(&pl.feed, "From people you follow", None);
    let feed = players.feed.as_deref().unwrap_or(&[]);
    let rows = feed_rows(feed, props.now);
    match card_body(
        players.feed.is_some(),
        rows.len(),
        failed || players.feed_failed,
    ) {
        CardBody::Loading => loading(pl.feed.body),
        CardBody::Empty => card_note(EMPTY_FEED, pl.feed.body),
        CardBody::Rows => feed_list(&rows, pl.feed.body),
        CardBody::Unknown => {}
    }
}

/// The body of the Following or search card.
#[allow(clippy::too_many_arguments)]
fn people_body(
    name: &str,
    parts: &CardParts,
    state: CardBody,
    rows: &[PlayerSummary],
    empty: &str,
    hint: Option<&str>,
    signed_in: bool,
    out: &mut Outcome,
) {
    let p = theme();
    let mut body = parts.body;
    if let Some(hint) = hint {
        let lines = wrap_lines(hint, TextStyle::Small, body.w, None).len() as f32
            * TextStyle::Small.spec().line_height;
        card_note(
            hint,
            Rect::new(body.x, body.bottom() - lines, body.w, lines),
        );
        body.h = (body.h - lines - space::S16).max(0.0);
    }
    match state {
        CardBody::Loading => loading(body),
        CardBody::Unknown => {}
        CardBody::Empty => card_note(empty, body),
        CardBody::Rows => {
            let n = rows.len();
            let content_h = n as f32 * PLAYER_ROW_H + (n - 1) as f32 * PLAYER_ROW_GAP;
            let w = if content_h > body.h {
                (body.w - SCROLL_GUTTER).max(0.0)
            } else {
                body.w
            };
            let scroll = id(name).with("scroll");
            scroll_area_on(scroll, body, content_h, p.surface, |content| {
                for (i, player) in rows.iter().enumerate() {
                    let rect = Rect::new(
                        content.x,
                        content.y + i as f32 * (PLAYER_ROW_H + PLAYER_ROW_GAP),
                        w,
                        PLAYER_ROW_H,
                    );
                    player_row(
                        id(name).with(("row", player.nickname.as_str())),
                        player,
                        rect,
                        signed_in,
                        out,
                    );
                }
            });
        }
    }
}

fn player_row(
    row_id: WidgetId,
    player: &PlayerSummary,
    rect: Rect,
    signed_in: bool,
    out: &mut Outcome,
) {
    let p = theme();
    let parts = player_row_parts(rect, player.followed);
    let res = interact(row_id, parts.hit, true, true);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        lerp(c(p.surface_raised), c(p.surface_hover), res.visual.hover),
    );
    nickname_avatar(
        parts.avatar.0,
        parts.avatar.1,
        PLAYER_AVATAR,
        &player.nickname,
        None,
    );
    draw_styled_ellipsized(
        &player.nickname,
        parts.name.x,
        parts.name.y,
        parts.name.w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    if res.clicked {
        out.players = Some(PlayersAction::Open(player.nickname.clone()));
    }
    let props = ButtonProps {
        enabled: signed_in,
        ..row_follow_props(player.followed, rect.w)
    };
    if button(row_id.with("follow"), parts.button, &props).clicked {
        out.players = Some(follow_action(&player.nickname, player.followed));
    }
}

/// Following someone, or the other way round, when `followed` is what the row shows now.
fn follow_action(nickname: &str, followed: bool) -> PlayersAction {
    if followed {
        PlayersAction::Unfollow(nickname.to_string())
    } else {
        PlayersAction::Follow(nickname.to_string())
    }
}

fn feed_list(rows: &[FeedRowView], body: Rect) {
    let p = theme();
    let mut layout = feed_row_layout(rows, body.w);
    let mut content_h: f32 = layout.iter().map(|r| r.0).sum();
    let mut w = body.w;
    if content_h > body.h {
        w = (body.w - SCROLL_GUTTER).max(0.0);
        layout = feed_row_layout(rows, w);
        content_h = layout.iter().map(|r| r.0).sum();
    }
    let (line, meta) = (
        TextStyle::Small.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    scroll_area_on(id("feed-scroll"), body, content_h, p.surface, |content| {
        let mut y = content.y;
        for (row, (h, lines)) in rows.iter().zip(&layout) {
            draw_rectangle(content.x, y, w, 1.0, c(p.border));
            nickname_avatar(
                content.x + FEED_AVATAR / 2.0,
                y + FEED_PAD_Y + FEED_AVATAR / 2.0,
                FEED_AVATAR,
                &row.nickname,
                None,
            );
            let x = content.x + FEED_AVATAR + NAME_GAP;
            let mut ty = y + FEED_PAD_Y;
            for l in lines {
                draw_styled(l, x, ty, TextStyle::Small, c(p.text));
                ty += line;
            }
            for l in feed_meta_lines(&row.meta, w) {
                draw_styled(&l, x, ty, TextStyle::Caption, c(p.text_muted));
                ty += meta;
            }
            debug_assert!(ty <= y + h);
            y += h;
        }
    });
}

// ---------------------------------------------------------------- profile

const CRUMB: &str = "Community \u{b7} Players";
const BEST_SUB: &str = "rank on each song's board \u{b7} score";
const BEST_HINT: &str = "Open a song in the Library to see its full leaderboard";
const NO_SCORES: &str = "No scores yet.";
const PROFILE_ERROR_TITLE: &str = "Couldn't load this profile";
const HERO_H: f32 = 224.0;
const HERO_PAD: f32 = space::S40;
const HERO_AVATAR: f32 = 144.0;
const HERO_GAP: f32 = space::S32;
const STAT_GAP: f32 = space::S40;
const BEST_ROW_H: f32 = 64.0;
const BEST_ROW_GAP: f32 = space::S12;
const BEST_COL_GAP: f32 = space::S24;
const RANK_W: f32 = 56.0;
const RANK_PAD: f32 = space::S8;
const RANK_H: f32 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfileLayout {
    pub back: Rect,
    /// The "Community · Players" line beside Back.
    pub crumb: Rect,
    pub hero: Rect,
    pub best: Rect,
}

pub fn profile_layout(content: Rect) -> ProfileLayout {
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let top = content.y + space::PAGE_TOP;
    let back = Rect::new(x, top, size::CONTROL, size::CONTROL);
    let crumb = Rect::new(
        back.right() + space::S16,
        top,
        (w - back.w - space::S16).max(0.0),
        back.h,
    );
    let hero = Rect::new(x, back.bottom() + space::S24, w, HERO_H);
    let best_y = hero.bottom() + space::S24;
    ProfileLayout {
        back,
        crumb,
        hero,
        best: Rect::new(
            x,
            best_y,
            w,
            (content.bottom() - PAGE_BOTTOM - best_y).max(0.0),
        ),
    }
}

/// Follow or Following in the hero card, right-aligned and centred on it.
pub fn hero_button_rect(hero: Rect, followed: bool) -> Rect {
    let props = follow_props(followed, ButtonSize::Medium);
    let (w, h) = (button_width(&props), ButtonSize::Medium.height());
    Rect::new(
        hero.right() - HERO_PAD - w,
        hero.y + (hero.h - h) / 2.0,
        w,
        h,
    )
}

/// A rank badge is as wide as "#99" at the text size.
fn rank_w() -> f32 {
    RANK_W.max(text_width("#99", TextStyle::BodyStrong) + 2.0 * RANK_PAD)
}

/// How a rank badge is filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankLook {
    /// #1: the accent.
    First,
    /// #2 and #3: the soft accent.
    Podium,
    Plain,
}

pub fn rank_look(rank: &str) -> RankLook {
    match rank.trim_start_matches('#').parse::<u32>() {
        Ok(1) => RankLook::First,
        Ok(2 | 3) => RankLook::Podium,
        _ => RankLook::Plain,
    }
}

/// The two columns of best songs: the first half (rounded up) on the left.
pub fn best_columns(n: usize) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
    let left = n.div_ceil(2);
    (0..left, left..n)
}

fn profile_page(profile: &ProfileState, props: &Props, content: Rect, out: &mut Outcome) {
    let p = theme();
    let lay = profile_layout(content);
    if icon_button(
        id("profile-back"),
        lay.back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked
    {
        out.players = Some(PlayersAction::CloseProfile);
    }
    let line = TextStyle::Small.spec().line_height;
    draw_styled_ellipsized(
        CRUMB,
        lay.crumb.x,
        lay.crumb.y + (lay.crumb.h - line) / 2.0,
        lay.crumb.w,
        TextStyle::Small,
        c(p.text_muted),
    );
    let view = profile.data.as_ref().map(profile_view);
    hero_card(
        profile,
        view.as_ref(),
        props,
        lay.hero,
        content.right() < WIDE_FROM,
        out,
    );
    best_card(
        profile,
        view.as_ref().map(|v| v.best.as_slice()),
        lay.best,
        out,
    );
}

fn hero_card(
    profile: &ProfileState,
    view: Option<&super::data::ProfileView>,
    props: &Props,
    rect: Rect,
    rail: bool,
    out: &mut Outcome,
) {
    let p = theme();
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::HERO, s);
    }
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::HERO,
        lerp(c(p.surface), c(p.accent_soft), 0.6),
    );
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::HERO,
            1.0,
            c(p.border),
        );
    }
    let name = profile.target.as_deref().unwrap_or("");
    nickname_avatar(
        rect.x + HERO_PAD + HERO_AVATAR / 2.0,
        rect.y + rect.h / 2.0,
        HERO_AVATAR,
        name,
        None,
    );
    let left = rect.x + HERO_PAD + HERO_AVATAR + HERO_GAP;

    // The stats and the button, from the right.
    let mut text_right = rect.right() - HERO_PAD;
    if let Some(v) = view {
        let mut edge = rect.right() - HERO_PAD;
        if props.account.is_none_or(|a| a.nickname != v.nickname) {
            let b = hero_button_rect(rect, v.followed);
            let props = ButtonProps {
                enabled: props.account.is_some(),
                ..follow_props(v.followed, ButtonSize::Medium)
            };
            if button(id("profile-follow"), b, &props).clicked {
                out.players = Some(follow_action(&v.nickname, v.followed));
            }
            edge = b.x - HERO_GAP;
        }
        let (number, label) = (TextStyle::H1, TextStyle::Small);
        let block = number.spec().line_height + label.spec().line_height;
        let top = rect.y + (rect.h - block) / 2.0;
        for (value, caption) in [(&v.following, "following"), (&v.followers, "followers")] {
            let w = text_width(value, number).max(text_width(caption, label));
            draw_styled(value, edge - w, top, number, c(p.text));
            draw_styled(
                caption,
                edge - w,
                top + number.spec().line_height,
                label,
                c(p.text_muted),
            );
            edge -= w + STAT_GAP;
        }
        text_right = edge + STAT_GAP - HERO_GAP;
    }

    let name_style = if rail {
        TextStyle::H1
    } else {
        TextStyle::Display
    };
    let name_h = name_style.spec().line_height;
    let block = name_h + space::S12 + ICON_PILL_H;
    let y = rect.y + (rect.h - block) / 2.0;
    draw_styled_ellipsized(
        name,
        left,
        y,
        (text_right - left).max(0.0),
        name_style,
        c(p.text),
    );
    let Some(v) = view else { return };
    let chip_y = y + name_h + space::S12;
    let accent = tone_color(ChipTone::Accent);
    let (level, _) = icon_pill(
        None,
        (left, chip_y),
        &v.level,
        None,
        tone_fill(ChipTone::Accent),
        accent,
    );
    let streak_x = level.right() + space::S12;
    if streak_x + icon_pill_width(&v.streak, true) <= text_right {
        icon_pill(
            None,
            (streak_x, chip_y),
            &v.streak,
            Some((Icon::Flame, accent)),
            tone_fill(ChipTone::Neutral),
            c(p.text),
        );
    }
}

fn best_card(profile: &ProfileState, best: Option<&[BestRowView]>, rect: Rect, out: &mut Outcome) {
    let p = theme();
    paint_card(rect, true);
    if let Some(message) = &profile.error {
        let target = profile.target.clone().unwrap_or_default();
        if empty_state(
            id("profile-state"),
            rect,
            Icon::Warning,
            PROFILE_ERROR_TITLE,
            message,
            Some("Retry"),
            None,
        )
        .primary
        {
            out.players = Some(PlayersAction::Open(target));
        }
        return;
    }
    let inner = rect.inset(space::CARD_PAD);
    let head_h = TextStyle::H2.spec().line_height;
    let title_w = draw_styled_ellipsized(
        "Best songs",
        inner.x,
        inner.y,
        inner.w,
        TextStyle::H2,
        c(p.text),
    );
    let small = TextStyle::Small.spec().line_height;
    let sub_x = inner.x + title_w + space::S16;
    let sub_w = draw_styled_ellipsized(
        BEST_SUB,
        sub_x,
        inner.y + (head_h - small) / 2.0,
        (inner.right() - sub_x).max(0.0),
        TextStyle::Small,
        c(p.text_muted),
    );
    let hint_w = text_width(BEST_HINT, TextStyle::Caption);
    if sub_x + sub_w + space::S24 + hint_w <= inner.right() {
        let cap = TextStyle::Caption.spec().line_height;
        draw_styled(
            BEST_HINT,
            inner.right() - hint_w,
            inner.y + (head_h - cap) / 2.0,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    let body = Rect::new(
        inner.x,
        inner.y + head_h + CARD_HEAD_GAP,
        inner.w,
        (inner.h - head_h - CARD_HEAD_GAP).max(0.0),
    );
    let Some(best) = best else {
        loading(body);
        return;
    };
    if best.is_empty() {
        draw_styled(NO_SCORES, body.x, body.y, TextStyle::Body, c(p.text_muted));
        return;
    }
    let (left, right) = best_columns(best.len());
    let cols = body.columns(&[1.0, 1.0], BEST_COL_GAP);
    for (col, range) in cols.iter().zip([left, right]) {
        for (i, row) in best[range].iter().enumerate() {
            best_row(
                row,
                Rect::new(
                    col.x,
                    col.y + i as f32 * (BEST_ROW_H + BEST_ROW_GAP),
                    col.w,
                    BEST_ROW_H,
                ),
            );
        }
    }
}

fn best_row(row: &BestRowView, rect: Rect) {
    let p = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    let badge = Rect::new(
        rect.x + space::S16,
        rect.y + (rect.h - RANK_H) / 2.0,
        rank_w(),
        RANK_H,
    );
    let (fill, ink) = match rank_look(&row.rank) {
        RankLook::First => (c(p.accent), c(p.on_accent)),
        RankLook::Podium => (c(p.accent_soft), c(p.accent_text)),
        RankLook::Plain => (c(p.surface), c(p.text)),
    };
    draw_rounded_rectangle(badge.x, badge.y, badge.w, badge.h, radius::CHIP, fill);
    let style = TextStyle::BodyStrong;
    let rank = ellipsize(&row.rank, style, badge.w - 2.0 * space::S4);
    let line = style.spec().line_height;
    draw_styled(
        &rank,
        badge.x + (badge.w - text_width(&rank, style)) / 2.0,
        badge.y + (badge.h - line) / 2.0,
        style,
        ink,
    );
    let score_w = text_width(&row.score, style);
    draw_styled(
        &row.score,
        rect.right() - space::S16 - score_w,
        rect.y + (rect.h - line) / 2.0,
        style,
        c(p.text),
    );
    let tx = badge.right() + space::S16;
    let tw = (rect.right() - space::S16 - score_w - space::S16 - tx).max(0.0);
    let ty = rect.y + (rect.h - line) / 2.0;
    match &row.title {
        Some(t) => draw_styled_ellipsized(t, tx, ty, tw, style, c(p.text)),
        None => draw_styled_ellipsized(UNKNOWN_SONG, tx, ty, tw, TextStyle::Body, c(p.text_muted)),
    };
}

// ---------------------------------------------------------------- dialogs

/// What a dialog asked for this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DialogAction {
    #[default]
    None,
    Submit,
    Cancel,
}

const SHARE_W: f32 = 680.0;
const NICKNAME_W: f32 = 560.0;
const RECOVERY_W: f32 = 560.0;
const REPORT_W: f32 = 560.0;
/// The modal's own padding (`kit::form`), which the body width is measured inside.
const MODAL_PAD: f32 = space::S32;
const NICKNAME_HINT: &str =
    "Other players see it next to what you share. 3 to 20 letters, digits, - or _.";
const RECOVERY_NOTE: &str =
    "Save this code now: it is not shown again. It restores your account on another computer";
const FIELD_H: f32 = size::CONTROL;
const BLOCK_GAP_Y: f32 = space::S16;
const LABEL_GAP: f32 = space::S8;
const ACTIONS_GAP: f32 = space::S24;
const BUTTON_GAP: f32 = space::S12;
const COLUMN_GAP: f32 = space::S16;
const DIFFICULTY_W: f32 = 120.0;
const STAR_COUNT: u8 = 5;
const NOTE_PAD_X: f32 = space::S16;
const NOTE_PAD_Y: f32 = 14.0;
const NOTE_ICON: f32 = 22.0;
const NOTE_LINES: usize = 2;
const KEY_TILE: f32 = 52.0;
const CODE_GROUPS_PER_LINE: usize = 5;
const CODE_PAD: f32 = space::S20;
const CODE_STYLE: TextStyle = TextStyle::H3;

fn dlg_id(name: &str) -> WidgetId {
    WidgetId::new("community-dialog").with(name)
}

pub(super) fn dialog_props(label: &str, kind: ButtonKind) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

/// The inside width of a form modal drawn from `spec`.
pub(super) fn modal_body_w(spec: &FormModal) -> f32 {
    (form_modal_rect(content_rect(), spec, 0.0).w - 2.0 * MODAL_PAD).max(0.0)
}

fn label_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height
}

/// A field's label, above `field`.
fn field_label(field: Rect, text: &str) {
    draw_styled_ellipsized(
        text,
        field.x,
        field.y - LABEL_GAP - label_h(),
        field.w,
        TextStyle::BodyStrong,
        c(theme().text),
    );
}

/// Cancel and the primary button on the row at `y`, right-aligned; `primary_w` is the widest
/// the primary button gets, so it does not change size while it works.
fn action_rects(body: Rect, y: f32, primary_w: f32) -> (Rect, Rect) {
    let cancel_w = button_width(&dialog_props("Cancel", ButtonKind::Secondary));
    let primary = Rect::new(body.right() - primary_w, y, primary_w, FIELD_H);
    (
        Rect::new(primary.x - BUTTON_GAP - cancel_w, y, cancel_w, FIELD_H),
        primary,
    )
}

fn loading_w(label: &str) -> f32 {
    button_width(&ButtonProps {
        label,
        loading: true,
        ..ButtonProps::default()
    })
}

/// A danger row inside a dialog: the lines of the message beside a warning icon.
pub fn error_row_h(lines: usize) -> f32 {
    2.0 * NOTE_PAD_Y + lines.max(1) as f32 * label_h()
}

pub(super) fn error_lines(msg: &str, w: f32) -> Vec<String> {
    wrap_lines(
        msg,
        TextStyle::BodyStrong,
        w - 2.0 * NOTE_PAD_X - NOTE_ICON - space::S12,
        Some(NOTE_LINES),
    )
}

pub(super) fn paint_error_row(r: Rect, lines: &[String]) {
    let tone = ChipTone::Danger;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, tone_fill(tone));
    draw_icon(
        Icon::Warning,
        r.x + NOTE_PAD_X + NOTE_ICON / 2.0,
        r.y + NOTE_PAD_Y + label_h() / 2.0,
        NOTE_ICON,
        tone_color(tone),
    );
    let tx = r.x + NOTE_PAD_X + NOTE_ICON + space::S12;
    for (i, line) in lines.iter().enumerate() {
        draw_styled(
            line,
            tx,
            r.y + NOTE_PAD_Y + i as f32 * label_h(),
            TextStyle::BodyStrong,
            tone_color(tone),
        );
    }
}

/// Where the share dialog's parts go, for a body of `body.w`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShareRects {
    pub title: Rect,
    pub subtitle: Rect,
    pub tags: Rect,
    pub difficulty: Rect,
    pub stars: Rect,
    pub info: Option<Rect>,
    pub rights: Rect,
    pub error: Option<Rect>,
    pub cancel: Rect,
    pub share: Rect,
    /// The body height the modal needs.
    pub height: f32,
}

pub fn share_rects(body: Rect, info: bool, error_h: Option<f32>) -> ShareRects {
    let col = (body.w - COLUMN_GAP) / 2.0;
    let mut y = body.y + label_h() + LABEL_GAP;
    let title = Rect::new(body.x, y, col, FIELD_H);
    let subtitle = Rect::new(body.x + col + COLUMN_GAP, y, col, FIELD_H);
    y = title.bottom() + BLOCK_GAP_Y + label_h() + LABEL_GAP;
    let tags = Rect::new(body.x, y, body.w, FIELD_H);
    y = tags.bottom() + BLOCK_GAP_Y;
    let difficulty = Rect::new(body.x, y, DIFFICULTY_W, size::HIT_MIN);
    let stars = Rect::new(
        body.x + DIFFICULTY_W,
        y,
        STAR_COUNT as f32 * size::HIT_MIN,
        size::HIT_MIN,
    );
    y = stars.bottom() + BLOCK_GAP_Y;
    let info = info.then(|| Rect::new(body.x, y, body.w, FIELD_H));
    if let Some(r) = info {
        y = r.bottom() + BLOCK_GAP_Y;
    }
    // The box, its gap and the label.
    let rights_w =
        (24.0 + space::S12 + text_width(super::RIGHTS_TEXT, TextStyle::Small) + space::S16)
            .min(body.w);
    let rights = Rect::new(body.x, y, rights_w, size::HIT_MIN);
    y = rights.bottom() + BLOCK_GAP_Y;
    let error = error_h.map(|h| Rect::new(body.x, y, body.w, h));
    if let Some(r) = error {
        y = r.bottom() + BLOCK_GAP_Y;
    }
    y += ACTIONS_GAP - BLOCK_GAP_Y;
    let (cancel, share) = action_rects(body, y, loading_w("Sharing..."));
    ShareRects {
        title,
        subtitle,
        tags,
        difficulty,
        stars,
        info,
        rights,
        error,
        cancel,
        share,
        height: share.bottom() - body.y,
    }
}

/// The Share dialog. Submit asks for the upload (the form decides if it is ready).
pub fn share_dialog(form: &mut ShareForm) -> DialogAction {
    let spec = FormModal {
        title: form.heading().into(),
        width: SHARE_W,
        dismissable: !form.submitting,
    };
    let w = modal_body_w(&spec);
    let info = form.info_line();
    let lines = form
        .error
        .as_deref()
        .map(|m| error_lines(m, w))
        .unwrap_or_default();
    let error_h = form.error.is_some().then(|| error_row_h(lines.len()));
    let height = share_rects(Rect::new(0.0, 0.0, w, 0.0), info.is_some(), error_h).height;
    let mut action = DialogAction::None;
    let res = form_modal(dlg_id("share"), &spec, height, |body| {
        action = draw_share(
            form,
            &share_rects(body, info.is_some(), error_h),
            info.as_deref(),
            &lines,
        );
    });
    if action == DialogAction::None && res.dismissed {
        action = DialogAction::Cancel;
    }
    action
}

fn draw_share(
    form: &mut ShareForm,
    r: &ShareRects,
    info: Option<&str>,
    lines: &[String],
) -> DialogAction {
    let p = theme();
    let id = dlg_id("share");
    if std::mem::take(&mut form.focus_pending) {
        focus::focus(id.with("title"));
    }
    let editable = !form.submitting;
    let mut entered = false;
    field_label(r.title, "Title");
    entered |= text_field(id.with("title"), r.title, &mut form.title, None, editable).clicked;
    field_label(
        r.subtitle,
        match form.kind {
            ItemKind::Song => "Artist",
            ItemKind::Course | ItemKind::KidsPack => "Description",
            ItemKind::LightPlugin => "Keyboard",
        },
    );
    entered |= text_field(
        id.with("subtitle"),
        r.subtitle,
        &mut form.subtitle,
        None,
        editable,
    )
    .clicked;
    field_label(r.tags, "Tags, separated by commas");
    entered |= text_field(id.with("tags"), r.tags, &mut form.tags, None, editable).clicked;

    draw_styled(
        "Difficulty",
        r.difficulty.x,
        r.difficulty.y + (r.difficulty.h - label_h()) / 2.0,
        TextStyle::BodyStrong,
        c(p.text),
    );
    star_picker(
        id.with("stars"),
        r.stars,
        &mut form.difficulty,
        STAR_COUNT,
        editable,
    );

    if let (Some(rect), Some(text)) = (r.info, info) {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            tone_fill(ChipTone::Info),
        );
        draw_icon(
            Icon::Info,
            rect.x + NOTE_PAD_X + 10.0,
            rect.y + rect.h / 2.0,
            20.0,
            tone_color(ChipTone::Info),
        );
        let tx = rect.x + NOTE_PAD_X + 20.0 + space::S12;
        let line = TextStyle::Small.spec().line_height;
        draw_styled_ellipsized(
            text,
            tx,
            rect.y + (rect.h - line) / 2.0,
            rect.right() - NOTE_PAD_X - tx,
            TextStyle::Small,
            tone_color(ChipTone::Info),
        );
    }

    let mut rights = if form.rights { Check::On } else { Check::Off };
    checkbox(
        id.with("rights"),
        r.rights,
        &mut rights,
        super::RIGHTS_TEXT,
        editable,
    );
    form.rights = rights == Check::On;

    if let Some(rect) = r.error {
        paint_error_row(rect, lines);
    }

    let cancel = button(
        id.with("cancel"),
        r.cancel,
        &ButtonProps {
            enabled: editable,
            ..dialog_props("Cancel", ButtonKind::Secondary)
        },
    );
    let label = if form.submitting {
        "Sharing..."
    } else {
        "Share"
    };
    let share = button(
        id.with("share"),
        r.share,
        &ButtonProps {
            loading: form.submitting,
            enabled: form.can_submit() || form.submitting,
            ..dialog_props(label, ButtonKind::Primary)
        },
    );
    if cancel.clicked {
        DialogAction::Cancel
    } else if share.clicked || (entered && form.can_submit()) {
        DialogAction::Submit
    } else {
        DialogAction::None
    }
}

/// Where the nickname dialog's parts go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NicknameRects {
    pub hint: Rect,
    pub field: Rect,
    pub cancel: Rect,
    pub create: Rect,
    pub height: f32,
}

pub fn nickname_rects(body: Rect, hint_lines: usize) -> NicknameRects {
    let small = TextStyle::Small.spec().line_height;
    let hint = Rect::new(body.x, body.y, body.w, hint_lines as f32 * small);
    let field = Rect::new(
        body.x,
        hint.bottom() + BLOCK_GAP_Y + label_h() + LABEL_GAP,
        body.w,
        FIELD_H,
    );
    // Room for the error line under the field, so the dialog does not change size with it.
    let y = field.bottom() + LABEL_GAP + small + ACTIONS_GAP;
    let (cancel, create) = action_rects(
        body,
        y,
        button_width(&dialog_props("Create account", ButtonKind::Primary)),
    );
    NicknameRects {
        hint,
        field,
        cancel,
        create,
        height: create.bottom() - body.y,
    }
}

/// The "Choose a nickname" dialog. Submit means Create account (or Enter in the field); the
/// caller validates and sends. Also drawn by Transcribe.
pub fn nickname_dialog(form: &mut NicknameForm) -> DialogAction {
    let spec = FormModal {
        title: "Choose a nickname".into(),
        width: NICKNAME_W,
        dismissable: true,
    };
    let hint = wrap_lines(NICKNAME_HINT, TextStyle::Small, modal_body_w(&spec), None);
    let height = nickname_rects(Rect::new(0.0, 0.0, modal_body_w(&spec), 0.0), hint.len()).height;
    let id = dlg_id("nickname");
    let mut action = DialogAction::None;
    let res = form_modal(id, &spec, height, |body| {
        let r = nickname_rects(body, hint.len());
        let line = TextStyle::Small.spec().line_height;
        for (i, text) in hint.iter().enumerate() {
            draw_styled(
                text,
                r.hint.x,
                r.hint.y + i as f32 * line,
                TextStyle::Small,
                c(theme().text_muted),
            );
        }
        if std::mem::take(&mut form.focus_pending) {
            focus::focus(id.with("nick"));
        }
        field_label(r.field, "Nickname");
        let entered = text_field(
            id.with("nick"),
            r.field,
            &mut form.nick,
            form.error.as_deref(),
            true,
        )
        .clicked;
        let cancel = button(
            id.with("cancel"),
            r.cancel,
            &dialog_props("Cancel", ButtonKind::Secondary),
        )
        .clicked;
        let create = button(
            id.with("create"),
            r.create,
            &dialog_props("Create account", ButtonKind::Primary),
        )
        .clicked;
        if cancel {
            action = DialogAction::Cancel;
        } else if create || entered {
            action = DialogAction::Submit;
        }
    });
    if action == DialogAction::None && res.dismissed {
        action = DialogAction::Cancel;
    }
    action
}

/// The recovery code in groups of four with spaces, `per_line` groups to a line. The server
/// sends it joined with hyphens; this is for reading only.
pub fn code_lines(code: &str, per_line: usize) -> Vec<String> {
    let clean: Vec<char> = code
        .chars()
        .filter(|ch| *ch != '-' && !ch.is_whitespace())
        .collect();
    let groups: Vec<String> = clean.chunks(4).map(|g| g.iter().collect()).collect();
    groups
        .chunks(per_line.max(1))
        .map(|line| line.join(" "))
        .collect()
}

/// Where the recovery-code dialog's parts go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecoveryRects {
    pub tile: Rect,
    pub caption: Rect,
    pub code: Rect,
    pub note: Rect,
    pub saved: Rect,
    pub height: f32,
}

pub fn recovery_rects(body: Rect, code_lines: usize, note_lines: usize) -> RecoveryRects {
    let small = TextStyle::Small.spec().line_height;
    let tile = Rect::new(body.x, body.y, KEY_TILE, KEY_TILE);
    let caption = Rect::new(
        tile.right() + space::S16,
        tile.y + (KEY_TILE - small) / 2.0,
        (body.right() - tile.right() - space::S16).max(0.0),
        small,
    );
    let code = Rect::new(
        body.x,
        tile.bottom() + BLOCK_GAP_Y,
        body.w,
        2.0 * CODE_PAD + code_lines as f32 * CODE_STYLE.spec().line_height,
    );
    let note = Rect::new(
        body.x,
        code.bottom() + BLOCK_GAP_Y,
        body.w,
        note_lines as f32 * small,
    );
    let w = button_width(&dialog_props("I saved it", ButtonKind::Primary));
    let saved = Rect::new(body.right() - w, note.bottom() + ACTIONS_GAP, w, FIELD_H);
    RecoveryRects {
        tile,
        caption,
        code,
        note,
        saved,
        height: saved.bottom() - body.y,
    }
}

/// A rounded box with a dashed outline.
fn paint_dashed_box(r: Rect, corner: f32, fill: crate::gfx::Color, line: crate::gfx::Color) {
    const DASH: f32 = 8.0;
    const GAP: f32 = 6.0;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, corner, fill);
    let edge = |x1: f32, y1: f32, x2: f32, y2: f32| {
        let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
        let (dx, dy) = ((x2 - x1) / len, (y2 - y1) / len);
        let mut at = 0.0;
        while at < len {
            let end = (at + DASH).min(len);
            crate::gfx::draw_line(
                x1 + dx * at,
                y1 + dy * at,
                x1 + dx * end,
                y1 + dy * end,
                1.0,
                line,
            );
            at += DASH + GAP;
        }
    };
    // The corners are rounded, so the dashes run along the straight parts.
    edge(r.x + corner, r.y + 0.5, r.right() - corner, r.y + 0.5);
    edge(
        r.x + corner,
        r.bottom() - 0.5,
        r.right() - corner,
        r.bottom() - 0.5,
    );
    edge(r.x + 0.5, r.y + corner, r.x + 0.5, r.bottom() - corner);
    edge(
        r.right() - 0.5,
        r.y + corner,
        r.right() - 0.5,
        r.bottom() - corner,
    );
}

/// The recovery-code dialog. It cannot be dismissed; true once "I saved it" is clicked.
pub fn recovery_dialog(code: &str) -> bool {
    let spec = FormModal {
        title: "Your account is ready".into(),
        width: RECOVERY_W,
        dismissable: false,
    };
    let w = modal_body_w(&spec);
    let lines = code_lines(code, CODE_GROUPS_PER_LINE);
    let note = wrap_lines(RECOVERY_NOTE, TextStyle::Small, w, None);
    let height = recovery_rects(Rect::new(0.0, 0.0, w, 0.0), lines.len(), note.len()).height;
    let mut saved = false;
    form_modal(dlg_id("recovery"), &spec, height, |body| {
        let p = theme();
        let r = recovery_rects(body, lines.len(), note.len());
        let tone = ChipTone::Success;
        draw_rounded_rectangle(
            r.tile.x,
            r.tile.y,
            r.tile.w,
            r.tile.h,
            14.0,
            tone_fill(tone),
        );
        draw_icon(
            Icon::Key,
            r.tile.x + r.tile.w / 2.0,
            r.tile.y + r.tile.h / 2.0,
            26.0,
            tone_color(tone),
        );
        draw_styled_ellipsized(
            "Your recovery code:",
            r.caption.x,
            r.caption.y,
            r.caption.w,
            TextStyle::Small,
            c(p.text_muted),
        );
        paint_dashed_box(r.code, radius::CONTROL, c(p.surface), c(p.border));
        let line_h = CODE_STYLE.spec().line_height;
        for (i, line) in lines.iter().enumerate() {
            let x = r.code.x + (r.code.w - text_width(line, CODE_STYLE)) / 2.0;
            draw_styled(
                line,
                x,
                r.code.y + CODE_PAD + i as f32 * line_h,
                CODE_STYLE,
                c(p.text),
            );
        }
        let small = TextStyle::Small.spec().line_height;
        for (i, line) in note.iter().enumerate() {
            draw_styled(
                line,
                r.note.x,
                r.note.y + i as f32 * small,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
        saved = button(
            dlg_id("recovery").with("saved"),
            r.saved,
            &dialog_props("I saved it", ButtonKind::Primary),
        )
        .clicked;
    });
    saved
}

/// Where the report dialog's parts go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReportRects {
    pub subject: Rect,
    pub reasons: Rect,
    pub cancel: Rect,
    pub send: Rect,
    pub height: f32,
}

pub fn report_rects(body: Rect) -> ReportRects {
    let small = TextStyle::Small.spec().line_height;
    let subject = Rect::new(body.x, body.y, body.w, small);
    let reasons = Rect::new(
        body.x,
        subject.bottom() + BLOCK_GAP_Y,
        body.w,
        REPORT_REASONS.len() as f32 * size::HIT_MIN,
    );
    let (cancel, send) = action_rects(
        body,
        reasons.bottom() + ACTIONS_GAP,
        loading_w("Sending..."),
    );
    ReportRects {
        subject,
        reasons,
        cancel,
        send,
        height: send.bottom() - body.y,
    }
}

/// The "Report a problem" dialog; Submit means Send with the chosen reason.
pub fn report_dialog(form: &mut ReportForm) -> DialogAction {
    let spec = FormModal {
        title: "Report a problem".into(),
        width: REPORT_W,
        dismissable: !form.sending,
    };
    let height = report_rects(Rect::new(0.0, 0.0, modal_body_w(&spec), 0.0)).height;
    let id = dlg_id("report");
    let mut action = DialogAction::None;
    let res = form_modal(id, &spec, height, |body| {
        let r = report_rects(body);
        let subject = format!("{} \u{b7} by {}", form.item.title, form.item.uploader);
        draw_styled_ellipsized(
            &subject,
            r.subject.x,
            r.subject.y,
            r.subject.w,
            TextStyle::Small,
            c(theme().text_muted),
        );
        let labels: Vec<&str> = REPORT_REASONS.iter().map(|(label, _)| *label).collect();
        radio_group(
            id.with("reasons"),
            r.reasons,
            &labels,
            &mut form.reason,
            !form.sending,
        );
        let cancel = button(
            id.with("cancel"),
            r.cancel,
            &ButtonProps {
                enabled: !form.sending,
                ..dialog_props("Cancel", ButtonKind::Secondary)
            },
        );
        let label = if form.sending { "Sending..." } else { "Send" };
        let send = button(
            id.with("send"),
            r.send,
            &ButtonProps {
                loading: form.sending,
                ..dialog_props(label, ButtonKind::Primary)
            },
        );
        if cancel.clicked {
            action = DialogAction::Cancel;
        } else if send.clicked {
            action = DialogAction::Submit;
        }
    });
    if action == DialogAction::None && res.dismissed {
        action = DialogAction::Cancel;
    }
    action
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::community::Request;
    use crate::gfx::KeyCode;
    use crate::scene::community::list::Step;
    use crate::ui::kit::FrameInput;
    use crate::ui::kit::overlay::{MENU_MIN_W, menu_item_rects, menu_rect};
    use crate::ui::kit::testing::{frame, keys, press, release};
    use crate::ui::shell::shell_layout;
    use community_proto::api::{BestSong, FeedItem, ItemKind, ListPage, PlayerProfile};
    use neothesia_core::design::studio::ThemeKind;
    use std::collections::HashMap;

    const NOW: i64 = 1_800_000_000;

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

    fn song(
        id: &str,
        title: &str,
        artist: &str,
        by: &str,
        tags: &[&str],
        difficulty: u8,
        downloads: u64,
        version: u32,
    ) -> ItemSummary {
        ItemSummary {
            subtitle: artist.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            difficulty,
            downloads,
            ..item(id, title, by, version)
        }
    }

    fn course(
        id: &str,
        title: &str,
        subtitle: &str,
        by: &str,
        difficulty: u8,
        downloads: u64,
        version: u32,
    ) -> ItemSummary {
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

    /// The boards' rows: Download, Downloaded and Update.
    fn list(kind: ItemKind) -> ListState {
        let mut l = ListState::new();
        l.kind = kind;
        l.sort = Sort::Popular;
        let (items, installed) = if kind == ItemKind::Song {
            (
                vec![
                    song(
                        "a",
                        "Clair de Lune",
                        "Claude Debussy",
                        "velvetkeys",
                        &["calm", "romantic"],
                        4,
                        2418,
                        1,
                    ),
                    song(
                        "b",
                        "Gymnop\u{e9}die No. 1",
                        "Erik Satie",
                        "noteowl",
                        &["calm", "waltz"],
                        2,
                        1936,
                        1,
                    ),
                    song(
                        "c",
                        "The Entertainer",
                        "Scott Joplin",
                        "brassbird",
                        &["ragtime"],
                        3,
                        1402,
                        2,
                    ),
                    song(
                        "d",
                        "Prelude in C, BWV 846",
                        "J. S. Bach",
                        "fermata_fox",
                        &["baroque", "arpeggios"],
                        3,
                        1177,
                        1,
                    ),
                    song(
                        "e",
                        "Minuet in G",
                        "Christian Petzold",
                        "tidewater88",
                        &["beginner", "baroque"],
                        1,
                        964,
                        1,
                    ),
                    song(
                        "f",
                        "Nocturne Op. 9 No. 2",
                        "Fr\u{e9}d\u{e9}ric Chopin",
                        "velvetkeys",
                        &["romantic"],
                        4,
                        811,
                        1,
                    ),
                    song(
                        "g",
                        "Canon in D",
                        "Johann Pachelbel",
                        "metronomad",
                        &["chords"],
                        2,
                        742,
                        1,
                    ),
                    song(
                        "h",
                        "Scarborough Fair",
                        "Traditional",
                        "quietthumb",
                        &["folk", "beginner"],
                        1,
                        503,
                        1,
                    ),
                ],
                HashMap::from([
                    ("b".to_string(), 1),
                    ("c".to_string(), 1),
                    ("g".to_string(), 1),
                ]),
            )
        } else {
            (
                vec![
                    course(
                        "a",
                        "Five-finger warm-ups",
                        "Six short lessons for both hands",
                        "noteowl",
                        1,
                        1204,
                        1,
                    ),
                    course(
                        "b",
                        "Reading the bass clef",
                        "Left-hand notes, one at a time",
                        "tidewater88",
                        2,
                        873,
                        1,
                    ),
                    course(
                        "c",
                        "Ragtime rhythm",
                        "Syncopation through The Entertainer",
                        "brassbird",
                        3,
                        655,
                        2,
                    ),
                    course(
                        "d",
                        "Baroque basics",
                        "Minuets by Bach and Petzold, hands apart",
                        "fermata_fox",
                        2,
                        410,
                        1,
                    ),
                    course(
                        "e",
                        "Chords from scratch",
                        "Triads in C, F and G",
                        "metronomad",
                        2,
                        388,
                        1,
                    ),
                    course(
                        "f",
                        "Arpeggio workout",
                        "Broken chords up and down the keys",
                        "quietthumb",
                        3,
                        201,
                        1,
                    ),
                ],
                HashMap::from([("a".to_string(), 1), ("c".to_string(), 1)]),
            )
        };
        let page = ListPage {
            items,
            page: 0,
            has_more: true,
        };
        l.apply_page(kind, page, installed);
        l
    }

    pub(crate) fn account() -> Account {
        Account {
            nickname: "moonlit_keys".into(),
            public_key: "k".into(),
        }
    }

    pub(crate) fn props<'a>(
        account: Option<&'a Account>,
        error: Option<&'a (String, bool)>,
    ) -> Props<'a> {
        Props {
            server: true,
            error,
            contact: Some("rights@community.example"),
            account,
            now: NOW,
        }
    }

    pub(crate) fn content(window: f32) -> Rect {
        shell_layout(window).content
    }

    fn run_with(
        l: &mut ListState,
        ui: &mut CommunityUi,
        tab: Tab,
        p: &Props,
        input: FrameInput,
        window: f32,
    ) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || {
            out = draw(
                ui,
                l,
                &mut PlayersState::new(),
                &ProfileState::default(),
                tab,
                p,
                content(window),
            )
        });
        out
    }

    fn click_at(
        l: &mut ListState,
        tab: Tab,
        p: &Props,
        (x, y): (f32, f32),
        window: f32,
    ) -> Outcome {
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

    /// At every text size each row's text stays inside it, and the downloads count stays whole.
    #[test]
    fn community_rows_hold_their_text_at_every_text_size() {
        use crate::ui::kit::testing::{assert_no_problems, drawn_at_scale, texts_crossing};
        let signed = account();
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for window in [1920.0, 1440.0] {
                for (name, kind, tab) in [
                    ("songs", ItemKind::Song, Tab::Songs),
                    ("courses", ItemKind::Course, Tab::Courses),
                ] {
                    let mut l = list(kind);
                    let n = l.items.len();
                    let mut boxes = Vec::new();
                    let texts = drawn_at_scale(pct, || {
                        let body = list_body(true, l.loaded, n, None);
                        let lay = page_layout(content(window), tab, &body);
                        let inner = lay.card.inset(CARD_PAD);
                        let w = if rows_height(n) > inner.h {
                            inner.w - SCROLL_GUTTER
                        } else {
                            inner.w
                        };
                        // Rows scrolled out of the card are clipped; only the shown ones are checked.
                        boxes = (0..n)
                            .map(|i| {
                                (
                                    "row",
                                    Rect::new(
                                        inner.x,
                                        inner.y + i as f32 * (row_h() + ROW_GAP),
                                        w,
                                        row_h(),
                                    ),
                                )
                            })
                            .filter(|(_, r)| r.bottom() <= inner.bottom())
                            .collect();
                        let mut ui = CommunityUi::default();
                        draw(
                            &mut ui,
                            &mut l,
                            &mut PlayersState::new(),
                            &ProfileState::default(),
                            tab,
                            &props(Some(&signed), None),
                            content(window),
                        );
                    });
                    for p in texts_crossing(&texts, &boxes) {
                        problems.push(format!("{name} at {pct}% and {window}: {p}"));
                    }
                    for t in texts.iter().filter(|t| {
                        t.text.contains("down") && t.text.starts_with(|c: char| c.is_ascii_digit())
                    }) {
                        if t.text.ends_with('\u{2026}') {
                            problems.push(format!(
                                "{name} at {pct}% and {window}: {:?} is cut",
                                t.text
                            ));
                        }
                    }
                }
            }
        }
        assert_no_problems("Community", problems);
    }

    /// Every page and dialog of the Community writers holds the app's own copy whole at every
    /// text size; only what players and files supplied may end in "…".
    #[test]
    fn the_community_pages_and_dialogs_keep_their_copy_whole_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_cut, texts_overlapping,
        };
        let signed = account();
        let offline = ("Can't reach the server".to_string(), true);
        // Titles, composers, nicknames and course names are the players'.
        let supplied = [
            "Clair de Lune",
            "Gymnop\u{e9}die No. 1",
            "The Entertainer",
            "Prelude in C, BWV 846",
            "Minuet in G",
            "Nocturne Op. 9 No. 2",
            "Canon in D",
            "Scarborough Fair",
            "A song not on Community",
            "Ode to Joy",
            "Claude Debussy",
            "Christian Petzold",
            "Fr\u{e9}d\u{e9}ric Chopin",
            "Johann Pachelbel",
            "Five-finger warm-ups",
            "Six short lessons for both hands",
            "Reading the bass clef",
            "Left-hand notes, one at a time",
            "Ragtime rhythm",
            "Syncopation through The Entertainer",
            "Baroque basics",
            "Minuets by Bach and Petzold, hands apart",
            "Chords from scratch",
            "Triads in C, F and G",
            "Arpeggio workout",
            "Broken chords up and down the keys",
            "Erik Satie",
            "J. S. Bach",
            "Scott Joplin",
            "Traditional",
            "velvetkeys",
            "noteowl",
            "brassbird",
            "tidewater88",
            "quietthumb",
            "metronomad",
            "pedalpaw",
            "pedal_point",
            "soft-pedal",
            "pedalsforward",
            "moonlit_keys",
            "fermata_fox",
        ];
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for window in [1920.0, 1440.0] {
                let mut report = |state: &str, texts: Vec<crate::gfx::record::Drawn>| {
                    // The song and course lists scroll under their footer, so their rows may overlap it.
                    let overlaps = if state == "songs" || state == "courses" {
                        Vec::new()
                    } else {
                        texts_overlapping(&texts)
                    };
                    for p in texts_cut(&texts, &supplied).into_iter().chain(overlaps) {
                        problems.push(format!("{state} at {pct}% and {window}: {p}"));
                    }
                };
                for (name, kind, tab) in [
                    ("songs", ItemKind::Song, Tab::Songs),
                    ("courses", ItemKind::Course, Tab::Courses),
                ] {
                    let mut l = list(kind);
                    report(
                        name,
                        drawn_at_scale(pct, || {
                            draw(
                                &mut CommunityUi::default(),
                                &mut l,
                                &mut PlayersState::new(),
                                &ProfileState::default(),
                                tab,
                                &props(Some(&signed), None),
                                content(window),
                            );
                        }),
                    );
                }
                let mut empty = ListState::new();
                report(
                    "offline",
                    drawn_at_scale(pct, || {
                        draw(
                            &mut CommunityUi::default(),
                            &mut empty,
                            &mut PlayersState::new(),
                            &ProfileState::default(),
                            Tab::Songs,
                            &props(Some(&signed), Some(&offline)),
                            content(window),
                        );
                    }),
                );
                let mut pl = players_state();
                for (name, profile) in [
                    ("players", ProfileState::default()),
                    ("profile", profile_of("velvetkeys", true)),
                    ("profile, not followed", profile_of("quietthumb", false)),
                ] {
                    report(
                        name,
                        drawn_at_scale(pct, || {
                            draw(
                                &mut CommunityUi::default(),
                                &mut list(ItemKind::Song),
                                &mut pl,
                                &profile,
                                Tab::Players,
                                &props(Some(&signed), None),
                                content(window),
                            );
                        }),
                    );
                }
                let mut share = ShareForm::for_song(
                    vec![1],
                    &community_proto::api::ShareMeta {
                        title: "Gymnop\u{e9}die No. 1".into(),
                        subtitle: "Erik Satie".into(),
                        difficulty: 2,
                        tags: vec![],
                        rights_confirmed: false,
                    },
                );
                share.rights = true;
                report(
                    "share",
                    drawn_at_scale(pct, || {
                        share_dialog(&mut share);
                    }),
                );
                let mut course = ShareForm::for_course(
                    "Five-finger warm-ups",
                    "Six short lessons for both hands",
                    crate::community::share::CourseShare {
                        songs: (0..6)
                            .map(|i| {
                                (
                                    std::path::PathBuf::from(format!("{i}.mid")),
                                    "x".to_string(),
                                )
                            })
                            .collect(),
                        ron: String::new(),
                    },
                );
                course.submitting = true;
                report(
                    "share course",
                    drawn_at_scale(pct, || {
                        share_dialog(&mut course);
                    }),
                );
                let mut nickname = NicknameForm::new();
                nickname.error = Some("That nickname is taken".into());
                report(
                    "nickname",
                    drawn_at_scale(pct, || {
                        nickname_dialog(&mut nickname);
                    }),
                );
                report(
                    "recovery",
                    drawn_at_scale(pct, || {
                        recovery_dialog(
                            "K7QF-2M9X-TR4D-88WN-PLQA-3VZ6-H2JC-9TEB-4UXD-7MNA-5RGY-2KWS-QH8F",
                        );
                    }),
                );
                let mut form = ReportForm::new(item("a", "Clair de Lune", "velvetkeys", 1));
                report(
                    "report",
                    drawn_at_scale(pct, || {
                        report_dialog(&mut form);
                    }),
                );
            }
        }
        assert_no_problems("Community", problems);
    }

    fn rows_of(l: &ListState, window: f32) -> Vec<RowParts> {
        let body = list_body(true, l.loaded, l.items.len(), None);
        let lay = page_layout(content(window), Tab::Songs, &body);
        let inner = lay.card.inset(CARD_PAD);
        (0..l.items.len())
            .map(|i| {
                row_parts(
                    Rect::new(
                        inner.x,
                        inner.y + i as f32 * (ROW_H + ROW_GAP),
                        inner.w,
                        ROW_H,
                    ),
                    window >= WIDE_FROM,
                )
            })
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
                for r in [
                    parts.cover,
                    parts.text,
                    parts.uploader,
                    parts.stars,
                    parts.downloads,
                    parts.action,
                    parts.more,
                ] {
                    assert!(
                        r.x >= inner.x && r.right() <= inner.right() + 0.01,
                        "{w}: {r:?}"
                    );
                }
                assert!(parts.text.w > 160.0, "{w}: {:?}", parts.text);
                assert!(
                    parts.action.h >= size::HIT_MIN
                        && parts.more.h >= size::HIT_MIN
                        && parts.more.w >= size::HIT_MIN
                );
                assert!(
                    parts.cover.right() < parts.text.x && parts.text.right() < parts.uploader.x
                );
            }
            let footer = layout.footer.unwrap();
            assert!(footer.h >= size::HIT_MIN && footer.bottom() <= content(w).bottom());
            assert!(layout.card.bottom() < footer.y);
            let (contact, prev, page, next) = footer_parts(footer);
            assert!(contact.right() < prev.x && prev.right() < page.x && page.right() < next.x);
            assert!(next.right() <= footer.right() + 0.01);
        }
    }

    fn crosses(a: Rect, b: Rect) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }

    #[test]
    fn six_tabs_fit_and_nothing_lands_on_them() {
        use crate::ui::kit::testing::drawn_at_scale;
        for (window, scale) in [(1440.0, 100), (1440.0, 130), (1920.0, 100), (1920.0, 130)] {
            drawn_at_scale(scale, || {
                let w = content(window).w - 2.0 * space::PAGE_X;
                let tabs = segmented_fit_width(&tab_labels(), false);
                assert!(tabs <= w, "{tabs} of {w} at {window}, {scale} %");
                for tab in TABS {
                    let l = lay(window, tab, &ListBody::Empty);
                    let tabs = l.tabs.unwrap();
                    let controls: Vec<Rect> = [l.search, l.sort, l.make, l.chips]
                        .into_iter()
                        .flatten()
                        .collect();
                    for (i, r) in controls.iter().enumerate() {
                        assert!(!crosses(*r, tabs), "{tab:?}: {r:?} on the tabs");
                        assert!(
                            r.x >= tabs.x && r.right() <= tabs.x + w + 0.5,
                            "{tab:?}: {r:?}"
                        );
                        assert!(r.bottom() <= l.card.y, "{tab:?}: {r:?} under the card");
                        for other in &controls[i + 1..] {
                            assert!(!crosses(*r, *other), "{tab:?}: {r:?} on {other:?}");
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn unavailable_has_no_tabs_search_or_footer() {
        let layout = lay(1920.0, Tab::Songs, &ListBody::Unavailable);
        assert!(
            layout.tabs.is_none()
                && layout.search.is_none()
                && layout.sort.is_none()
                && layout.footer.is_none()
        );
        let with_tabs = lay(1920.0, Tab::Songs, &ListBody::Empty);
        assert!(with_tabs.tabs.is_some() && with_tabs.search.is_some() && with_tabs.sort.is_some());
        let players = lay(1920.0, Tab::Players, &ListBody::Empty);
        assert!(
            players.tabs.is_some()
                && players.search.is_some()
                && players.sort.is_none()
                && players.footer.is_none()
        );

        // A click where the Courses tab would be does nothing.
        let would_be = with_tabs.tabs.unwrap();
        let courses = Rect::new(
            would_be.x + would_be.w / 2.0 - 10.0,
            would_be.y,
            20.0,
            would_be.h,
        );
        let p = Props {
            server: false,
            error: None,
            contact: None,
            account: None,
            now: NOW,
        };
        let mut l = ListState::new();
        assert_eq!(
            click_at(&mut l, Tab::Songs, &p, mid(courses), 1920.0),
            Outcome::default()
        );
        assert!(draw_headless(&mut l, Tab::Songs, &p, ThemeKind::Dark, 1920.0) > 10);
    }

    #[test]
    fn a_tab_click_reports_the_tab_and_switching_sends_one_list_request() {
        let mut l = list(ItemKind::Song);
        let acct = account();
        let p = props(Some(&acct), None);
        let tabs = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None })
            .tabs
            .unwrap();
        let courses = segmented_fit_rects(tabs, &tab_labels(), false)[1];
        let out = click_at(&mut l, Tab::Songs, &p, mid(courses), 1920.0);
        assert_eq!(
            out,
            Outcome {
                tab: Some(Tab::Courses),
                ..Outcome::default()
            }
        );
        let mut current = Tab::Songs;
        let requests = super::super::switch_tab(&mut current, &mut l, true, Tab::Courses);
        assert_eq!(current, Tab::Courses);
        assert_eq!(l.kind, ItemKind::Course);
        assert_eq!(requests.len(), 1);
        assert!(matches!(
            &requests[0],
            Request::List {
                kind: ItemKind::Course,
                ..
            }
        ));
    }

    #[test]
    fn enter_in_the_search_field_asks_for_a_search_with_the_query() {
        let mut l = list(ItemKind::Song);
        let p = props(None, None);
        let search = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None })
            .search
            .unwrap();
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        let (x, y) = mid(search);
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            FrameInput::default(),
            1920.0,
        );
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, release(x, y), 1920.0);
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            FrameInput {
                typed: "moon".into(),
                ..FrameInput::default()
            },
            1920.0,
        );
        assert_eq!(l.search.text, "moon");
        let out = run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            keys(&[KeyCode::Enter]),
            1920.0,
        );
        crate::ui::kit::reset();
        assert_eq!(out.list, Some(ListAction::Search));
        let Step::Send(requests) = l.act(ListAction::Search) else {
            panic!("search sends")
        };
        assert!(requests.iter().any(
            |r| matches!(r, Request::List { query, .. } if query.q.as_deref() == Some("moon"))
        ));
    }

    #[test]
    fn a_download_click_sends_the_download_and_downloaded_rows_have_no_button() {
        let mut l = list(ItemKind::Song);
        let acct = account();
        let p = props(Some(&acct), None);
        let rows = rows_of(&l, 1920.0);
        let out = click_at(&mut l, Tab::Songs, &p, mid(rows[0].action), 1920.0);
        let Some(ListAction::Download(item)) = out.list else {
            panic!("download expected, got {out:?}")
        };
        assert_eq!(item.id, "a");
        let Step::Send(requests) = l.act(ListAction::Download(item)) else {
            panic!("download sends")
        };
        assert!(matches!(&requests[..], [Request::Download { id, version: 1, .. }] if id == "a"));
        // Downloaded is a label; Update downloads the newer version.
        assert_eq!(
            click_at(&mut l, Tab::Songs, &p, mid(rows[1].action), 1920.0),
            Outcome::default()
        );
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
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            FrameInput::default(),
            1920.0,
        );
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, release(x, y), 1920.0);
        assert!(ui.overlays.is_open(), "the menu opened");
        let items = vec![MenuItem::new("Report")];
        let menu = menu_rect(more, &items, MENU_MIN_W);
        let (mx, my) = mid(menu_item_rects(menu, &items)[0]);
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            FrameInput::default(),
            1920.0,
        );
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(mx, my), 1920.0);
        let out = run_with(&mut l, &mut ui, Tab::Songs, &p, release(mx, my), 1920.0);
        crate::ui::kit::reset();
        assert!(
            matches!(&out.list, Some(ListAction::Report(i)) if i.id == "b"),
            "{out:?}"
        );
    }

    #[test]
    fn ones_own_kids_pack_offers_delete_and_asks_before_doing_it() {
        let signed = account();
        let p = props(Some(&signed), None);
        let mut l = ListState::new();
        l.kids.items = vec![ItemSummary {
            kind: ItemKind::KidsPack,
            uploader: signed.nickname.clone(),
            ..item("moonlit_keys/frere-jacques-1", "Fr\u{e8}re Jacques", "", 1)
        }];
        l.kids.loaded = true;
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        let tap = |l: &mut ListState, ui: &mut CommunityUi, (x, y): (f32, f32)| {
            let mut out = Outcome::default();
            for input in [FrameInput::default(), press(x, y), release(x, y)] {
                out = run_with(l, ui, Tab::ForKids, &p, input, 1920.0);
            }
            out
        };
        let lay = page_layout(
            content(1920.0),
            Tab::ForKids,
            &ListBody::Rows { banner: None },
        );
        let view = lay.card.inset(CARD_PAD);
        let row = Rect::new(view.x, view.y, view.w, kids_view::row_h());
        let more = kids_view::row_parts(row).more;
        tap(&mut l, &mut ui, mid(more));
        let items = vec![MenuItem::new("Delete").danger()];
        let menu = menu_rect(more, &items, MENU_MIN_W);
        let out = tap(&mut l, &mut ui, mid(menu_item_rects(menu, &items)[0]));
        assert_eq!(out.kids, None, "asked first");
        assert!(out.list.is_none(), "no report of one's own");
        assert!(ui.overlays.is_open() && ui.delete_item.is_some());
        let mut out = run_with(
            &mut l,
            &mut ui,
            Tab::ForKids,
            &p,
            FrameInput::default(),
            1920.0,
        );
        // Cancel has the focus; Delete is the other button.
        for key in [KeyCode::Tab, KeyCode::Enter] {
            out = run_with(&mut l, &mut ui, Tab::ForKids, &p, keys(&[key]), 1920.0);
        }
        assert!(matches!(out.kids, Some(KidsAction::Delete(_))), "{out:?}");
        crate::ui::kit::reset();
    }

    #[test]
    fn retry_is_only_on_the_offline_state() {
        let offline = ("Can't reach the server".to_string(), true);
        let other = (
            "Too many requests, try again in a minute".to_string(),
            false,
        );
        let body_offline = list_body(true, false, 0, Some(&offline));
        assert_eq!(body_offline, ListBody::Offline);
        let layout = lay(1920.0, Tab::Songs, &body_offline);
        let (retry, _) = crate::ui::kit::display::empty_button_rects(
            layout.card,
            OFFLINE_TITLE,
            OFFLINE_BODY,
            Some("Retry"),
            None,
        );
        assert!(retry.h >= size::HIT_MIN);
        let mut l = ListState::new();
        let out = click_at(
            &mut l,
            Tab::Songs,
            &props(None, Some(&offline)),
            mid(retry),
            1920.0,
        );
        assert_eq!(out.list, Some(ListAction::Retry));

        // Another error is a banner above the rows: nothing there retries.
        let mut loaded = list(ItemKind::Song);
        let p = props(None, Some(&other));
        assert!(matches!(
            list_body(true, true, 3, Some(&other)),
            ListBody::Rows { banner: Some(_) }
        ));
        assert_eq!(
            click_at(&mut loaded, Tab::Songs, &p, mid(retry), 1920.0).list,
            None
        );
        // Even with no rows to show.
        let mut empty = ListState::new();
        assert_eq!(
            click_at(&mut empty, Tab::Songs, &p, mid(retry), 1920.0).list,
            None
        );
    }

    #[test]
    fn prev_and_next_change_the_page_only_when_there_is_one() {
        let mut l = list(ItemKind::Song);
        let p = props(None, None);
        let (_, prev, _, next) = footer_parts(
            lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None })
                .footer
                .unwrap(),
        );
        // Page 1: Prev is disabled.
        assert_eq!(
            click_at(&mut l, Tab::Songs, &p, mid(prev), 1920.0).list,
            None
        );
        let out = click_at(&mut l, Tab::Songs, &p, mid(next), 1920.0);
        assert_eq!(out.list, Some(ListAction::Next));
        let Step::Send(requests) = l.act(ListAction::Next) else {
            panic!("next sends")
        };
        assert_eq!((l.page, requests.len()), (1, 1));
        assert!(matches!(&requests[0], Request::List { query, .. } if query.page == 1));
        l.has_more = false;
        assert_eq!(
            click_at(&mut l, Tab::Songs, &p, mid(next), 1920.0).list,
            None,
            "no Next on the last page"
        );
        assert_eq!(
            click_at(&mut l, Tab::Songs, &p, mid(prev), 1920.0).list,
            Some(ListAction::Prev)
        );
        let Step::Send(requests) = l.act(ListAction::Prev) else {
            panic!("prev sends")
        };
        assert_eq!((l.page, requests.len()), (0, 1));
    }

    #[test]
    fn choosing_the_other_sort_asks_for_it() {
        let mut l = list(ItemKind::Song);
        l.sort = Sort::New;
        let p = props(None, None);
        let sort = lay(1920.0, Tab::Songs, &ListBody::Rows { banner: None })
            .sort
            .unwrap();
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        let (x, y) = mid(sort);
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            FrameInput::default(),
            1920.0,
        );
        run_with(&mut l, &mut ui, Tab::Songs, &p, press(x, y), 1920.0);
        run_with(&mut l, &mut ui, Tab::Songs, &p, release(x, y), 1920.0);
        assert!(ui.overlays.is_open());
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            keys(&[KeyCode::Down]),
            1920.0,
        );
        run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            keys(&[KeyCode::Enter]),
            1920.0,
        );
        let out = run_with(
            &mut l,
            &mut ui,
            Tab::Songs,
            &p,
            FrameInput::default(),
            1920.0,
        );
        crate::ui::kit::reset();
        assert_eq!(out.list, Some(ListAction::Sort(Sort::Popular)));
        let Step::Send(requests) = l.act(ListAction::Sort(Sort::Popular)) else {
            panic!("sort sends")
        };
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
        assert!(
            !click_at(
                &mut l,
                Tab::Songs,
                &props(Some(&signed), None),
                mid(pill),
                1920.0
            )
            .sign_in
        );
    }

    fn draw_headless(
        l: &mut ListState,
        tab: Tab,
        p: &Props,
        kind: ThemeKind,
        window: f32,
    ) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = CommunityUi::default();
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(window, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(
                        &mut ui,
                        l,
                        &mut PlayersState::new(),
                        &ProfileState::default(),
                        tab,
                        p,
                        content(window),
                    );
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
        let other = (
            "Too many requests, try again in a minute".to_string(),
            false,
        );
        let signed = account();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for tab in [Tab::Songs, Tab::Courses] {
                    let mut l = list(if tab == Tab::Songs {
                        ItemKind::Song
                    } else {
                        ItemKind::Course
                    });
                    assert!(
                        draw_headless(&mut l, tab, &props(Some(&signed), None), kind, w) > 80,
                        "rows {kind:?} {w}"
                    );
                    assert!(
                        draw_headless(&mut l, tab, &props(None, Some(&other)), kind, w) > 80,
                        "banner {kind:?} {w}"
                    );
                    let mut fresh = ListState::new();
                    assert!(
                        draw_headless(&mut fresh, tab, &props(None, None), kind, w) > 20,
                        "loading {kind:?} {w}"
                    );
                    assert!(
                        draw_headless(&mut fresh, tab, &props(None, Some(&offline)), kind, w) > 20,
                        "offline {kind:?} {w}"
                    );
                    fresh.loaded = true;
                    assert!(
                        draw_headless(&mut fresh, tab, &props(None, None), kind, w) > 20,
                        "empty {kind:?} {w}"
                    );
                }
                let mut l = ListState::new();
                let none = Props {
                    server: false,
                    error: None,
                    contact: None,
                    account: None,
                    now: NOW,
                };
                assert!(
                    draw_headless(&mut l, Tab::Songs, &none, kind, w) > 10,
                    "unavailable {kind:?} {w}"
                );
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
        let signed = Account {
            nickname: "a_nickname_of_20_chrs".into(),
            public_key: "k".into(),
        };
        for w in [1920.0, 1440.0] {
            assert!(
                draw_headless(
                    &mut l,
                    Tab::Songs,
                    &props(Some(&signed), None),
                    ThemeKind::Dark,
                    w
                ) > 80
            );
        }
        let pill = pill_rect(
            lay(1920.0, Tab::Songs, &ListBody::Empty).header,
            &signed.nickname,
        );
        assert!(pill.w <= PILL_MAX_W + 0.01);
    }

    // ------------------------------------------------------------ players and profile

    fn player(nick: &str, followed: bool) -> PlayerSummary {
        PlayerSummary {
            nickname: nick.into(),
            followed,
        }
    }

    fn feed_item(nick: &str, title: Option<&str>, score: u64, rank: u32, ago: i64) -> FeedItem {
        FeedItem {
            nickname: nick.into(),
            song_id: "s".into(),
            song_title: title.map(String::from),
            score,
            rank_at_time: rank,
            played_at: NOW - ago,
        }
    }

    /// Following, a search for "pedal" and a feed, all answered.
    fn players_state() -> PlayersState {
        let mut s = PlayersState::new();
        s.apply_following(
            [
                "velvetkeys",
                "noteowl",
                "brassbird",
                "tidewater88",
                "quietthumb",
                "metronomad",
            ]
            .map(|n| player(n, true))
            .to_vec(),
        );
        s.apply_results(
            "pedal".into(),
            vec![
                player("pedalpaw", false),
                player("pedal_point", true),
                player("soft-pedal", false),
                player("pedalsforward", false),
            ],
        );
        s.apply_feed(vec![
            feed_item("velvetkeys", Some("Clair de Lune"), 96_420, 1, 2 * 3600),
            feed_item(
                "noteowl",
                Some("Gymnop\u{e9}die No. 1"),
                88_310,
                4,
                5 * 3600,
            ),
            feed_item("brassbird", Some("The Entertainer"), 84_150, 7, 30 * 3600),
            feed_item("tidewater88", None, 71_900, 12, 31 * 3600),
            feed_item(
                "quietthumb",
                Some("Scarborough Fair"),
                69_040,
                3,
                2 * 86_400 + 60,
            ),
        ]);
        s.search.text = "pedal".into();
        s
    }

    fn best_songs() -> Vec<BestSong> {
        let rows: [(Option<&str>, u32, u64); 12] = [
            (Some("Clair de Lune"), 1, 96_420),
            (Some("Nocturne Op. 9 No. 2"), 2, 91_880),
            (Some("Gymnop\u{e9}die No. 1"), 4, 88_310),
            (Some("The Entertainer"), 7, 84_150),
            (Some("F\u{fc}r Elise"), 12, 79_900),
            (None, 3, 77_200),
            (Some("Canon in D"), 18, 71_430),
            (Some("Minuet in G"), 25, 64_000),
            (Some("Prelude in C, BWV 846"), 9, 61_870),
            (Some("Scarborough Fair"), 31, 58_300),
            (Some("Arabesque No. 1"), 6, 55_120),
            (Some("Ode to Joy"), 40, 49_760),
        ];
        rows.iter()
            .enumerate()
            .map(|(i, (t, rank, score))| BestSong {
                song_id: format!("s{i}"),
                song_title: t.map(String::from),
                score: *score,
                rank: *rank,
            })
            .collect()
    }

    fn profile_of(nick: &str, followed: bool) -> ProfileState {
        let mut st = ProfileState::default();
        st.open(nick.into());
        st.apply(PlayerProfile {
            nickname: nick.into(),
            level: 14,
            current_streak: 23,
            best_streak: 41,
            followers: 128,
            following: 37,
            best: best_songs(),
            followed,
        });
        st
    }

    fn run_pl(
        ui: &mut CommunityUi,
        pl: &mut PlayersState,
        pr: &ProfileState,
        p: &Props,
        input: FrameInput,
        window: f32,
    ) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || {
            out = draw(
                ui,
                &mut ListState::new(),
                pl,
                pr,
                Tab::Players,
                p,
                content(window),
            )
        });
        out
    }

    fn click_pl(
        pl: &mut PlayersState,
        pr: &ProfileState,
        p: &Props,
        (x, y): (f32, f32),
        window: f32,
    ) -> Outcome {
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        run_pl(&mut ui, pl, pr, p, FrameInput::default(), window);
        run_pl(&mut ui, pl, pr, p, press(x, y), window);
        let out = run_pl(&mut ui, pl, pr, p, release(x, y), window);
        crate::ui::kit::reset();
        out
    }

    fn players_rects(window: f32, banner: bool) -> PlayersLayout {
        players_layout(lay(window, Tab::Players, &ListBody::Loading).card, banner)
    }

    fn row_rect(card: &CardParts, i: usize) -> Rect {
        Rect::new(
            card.body.x,
            card.body.y + i as f32 * (PLAYER_ROW_H + PLAYER_ROW_GAP),
            card.body.w,
            PLAYER_ROW_H,
        )
    }

    #[test]
    fn the_three_cards_and_their_rows_fit_at_both_widths() {
        for w in [1920.0, 1440.0] {
            let area = lay(w, Tab::Players, &ListBody::Loading).card;
            for banner in [false, true] {
                let pl = players_layout(area, banner);
                let cards = [pl.following, pl.search, pl.feed];
                assert_eq!(pl.banner.is_some(), banner);
                for c in cards {
                    assert!(
                        (c.card.w - cards[0].card.w).abs() < 0.01,
                        "{w}: equal cards"
                    );
                    assert!(
                        c.card.x >= area.x
                            && c.card.right() <= area.right() + 0.01
                            && c.card.bottom() <= area.bottom() + 0.01
                    );
                    assert!(c.head.bottom() < c.body.y && c.body.h > 300.0);
                }
                assert!((cards[1].card.x - cards[0].card.right() - space::CARD_GAP).abs() < 0.01);
                if let Some(b) = pl.banner {
                    assert!(b.bottom() < cards[0].card.y);
                }
            }
            let card = players_rects(w, false).search;
            for followed in [false, true] {
                let row = row_rect(&card, 0);
                let parts = player_row_parts(row, followed);
                assert!(parts.button.h >= size::HIT_MIN && parts.hit.h >= size::HIT_MIN);
                assert!(
                    parts.button.x >= row.x
                        && parts.button.right() <= row.right()
                        && parts.hit.right() < parts.button.x
                );
                // A 10-letter nickname fits whole.
                assert!(
                    parts.name.w >= text_width("velvetkeys", TextStyle::BodyStrong),
                    "{w}: the name has room: {:?}",
                    parts.name
                );
                assert!(parts.name.right() < parts.button.x);
            }
        }
    }

    #[test]
    fn a_follow_click_asks_to_follow_and_a_following_click_to_unfollow() {
        let acct = account();
        let p = props(Some(&acct), None);
        let mut pl = players_state();
        let rects = players_rects(1920.0, false);
        let results = player_row_parts(row_rect(&rects.search, 0), false);
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(results.button),
            1920.0,
        );
        assert_eq!(out.players, Some(PlayersAction::Follow("pedalpaw".into())));
        let following = player_row_parts(row_rect(&rects.following, 0), true);
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(following.button),
            1920.0,
        );
        assert_eq!(
            out.players,
            Some(PlayersAction::Unfollow("velvetkeys".into()))
        );
        // A followed search row offers Following too.
        let second = player_row_parts(row_rect(&rects.search, 1), true);
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(second.button),
            1920.0,
        );
        assert_eq!(
            out.players,
            Some(PlayersAction::Unfollow("pedal_point".into()))
        );
    }

    #[test]
    fn a_row_click_opens_that_profile_and_the_button_does_not() {
        let acct = account();
        let p = props(Some(&acct), None);
        let mut pl = players_state();
        let rects = players_rects(1920.0, false);
        let parts = player_row_parts(row_rect(&rects.search, 1), true);
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(parts.name),
            1920.0,
        );
        assert_eq!(out.players, Some(PlayersAction::Open("pedal_point".into())));
        let parts = player_row_parts(row_rect(&rects.following, 2), true);
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            (parts.avatar.0, parts.avatar.1),
            1920.0,
        );
        assert_eq!(out.players, Some(PlayersAction::Open("brassbird".into())));
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(parts.button),
            1920.0,
        );
        assert!(
            !matches!(out.players, Some(PlayersAction::Open(_))),
            "the button is not the row"
        );
    }

    #[test]
    fn signed_out_the_follow_buttons_do_nothing() {
        let p = props(None, None);
        let mut pl = players_state();
        let rects = players_rects(1920.0, false);
        let parts = player_row_parts(row_rect(&rects.search, 0), false);
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(parts.button),
            1920.0,
        );
        assert_eq!(out.players, None);
        // The row still opens the profile.
        let out = click_pl(
            &mut pl,
            &ProfileState::default(),
            &p,
            mid(parts.name),
            1920.0,
        );
        assert_eq!(out.players, Some(PlayersAction::Open("pedalpaw".into())));
    }

    #[test]
    fn enter_in_the_players_search_asks_for_that_search() {
        let acct = account();
        let p = props(Some(&acct), None);
        let mut pl = PlayersState::new();
        let search = lay(1920.0, Tab::Players, &ListBody::Loading)
            .search
            .unwrap();
        let (x, y) = mid(search);
        crate::ui::kit::reset();
        let mut ui = CommunityUi::default();
        let none = ProfileState::default();
        run_pl(&mut ui, &mut pl, &none, &p, FrameInput::default(), 1920.0);
        run_pl(&mut ui, &mut pl, &none, &p, press(x, y), 1920.0);
        run_pl(&mut ui, &mut pl, &none, &p, release(x, y), 1920.0);
        run_pl(
            &mut ui,
            &mut pl,
            &none,
            &p,
            FrameInput {
                typed: " pedal ".into(),
                ..FrameInput::default()
            },
            1920.0,
        );
        let out = run_pl(&mut ui, &mut pl, &none, &p, keys(&[KeyCode::Enter]), 1920.0);
        crate::ui::kit::reset();
        assert_eq!(out.players, Some(PlayersAction::Search("pedal".into())));
        assert_eq!(pl.search.placeholder(), "Search players");
    }

    #[test]
    fn the_cards_say_loading_empty_or_nothing_when_the_request_failed() {
        assert_eq!(card_body(false, 0, false), CardBody::Loading);
        assert_eq!(card_body(false, 0, true), CardBody::Unknown);
        assert_eq!(card_body(true, 0, false), CardBody::Empty);
        assert_eq!(card_body(true, 0, true), CardBody::Empty);
        assert_eq!(card_body(true, 3, true), CardBody::Rows);
        assert_eq!(
            EMPTY_FOLLOWING,
            "You don't follow anyone yet. Search for a player to follow them."
        );
        assert_eq!(
            EMPTY_FEED,
            "Nothing yet. Scores from people you follow show here."
        );
        assert_eq!(NO_PLAYERS, "No players found.");
    }

    #[test]
    fn a_long_feed_line_wraps_to_at_most_three_lines() {
        let rows = feed_rows(
            &[
                feed_item("velvetkeys", Some("Clair de Lune"), 96_420, 1, 60),
                feed_item(
                    "a_nickname_of_20_chrs",
                    Some(&"A very long title ".repeat(12)),
                    1,
                    99,
                    60,
                ),
            ],
            NOW,
        );
        let laid = feed_row_layout(&rows, 400.0);
        assert!(
            laid[0].1.len() <= 2 && laid[1].1.len() == 3,
            "{:?}",
            laid.iter().map(|l| l.1.len()).collect::<Vec<_>>()
        );
        assert!(laid[1].0 > laid[0].0);
        let line = TextStyle::Small.spec().line_height;
        assert_eq!(
            laid[1].0,
            2.0 * FEED_PAD_Y + 3.0 * line + TextStyle::Caption.spec().line_height
        );
    }

    #[test]
    fn rank_badges_and_columns() {
        assert_eq!(rank_look("#1"), RankLook::First);
        assert_eq!(
            (rank_look("#2"), rank_look("#3")),
            (RankLook::Podium, RankLook::Podium)
        );
        assert_eq!(
            (rank_look("#4"), rank_look("#12"), rank_look("?")),
            (RankLook::Plain, RankLook::Plain, RankLook::Plain)
        );
        assert_eq!(best_columns(12), (0..6, 6..12));
        assert_eq!(best_columns(5), (0..3, 3..5));
        assert_eq!(best_columns(1), (0..1, 1..1));
        assert_eq!(best_columns(0), (0..0, 0..0));
    }

    #[test]
    fn the_profile_has_back_a_follow_button_and_none_on_your_own() {
        let acct = account();
        let p = props(Some(&acct), None);
        for w in [1920.0, 1440.0] {
            let l = profile_layout(content(w));
            assert!(l.back.w >= size::HIT_MIN && l.back.h >= size::HIT_MIN);
            assert!(l.hero.bottom() < l.best.y && l.best.bottom() <= content(w).bottom());
            let mut pl = PlayersState::new();
            let out = click_pl(&mut pl, &profile_of("velvetkeys", true), &p, mid(l.back), w);
            assert_eq!(out.players, Some(PlayersAction::CloseProfile));
            let out = click_pl(
                &mut pl,
                &profile_of("velvetkeys", true),
                &p,
                mid(hero_button_rect(l.hero, true)),
                w,
            );
            assert_eq!(
                out.players,
                Some(PlayersAction::Unfollow("velvetkeys".into()))
            );
            let out = click_pl(
                &mut pl,
                &profile_of("noteowl", false),
                &p,
                mid(hero_button_rect(l.hero, false)),
                w,
            );
            assert_eq!(out.players, Some(PlayersAction::Follow("noteowl".into())));
            // Your own profile has no Follow button; signed out it does nothing.
            let out = click_pl(
                &mut pl,
                &profile_of("moonlit_keys", false),
                &p,
                mid(hero_button_rect(l.hero, false)),
                w,
            );
            assert_eq!(out.players, None);
            let out = click_pl(
                &mut pl,
                &profile_of("noteowl", false),
                &props(None, None),
                mid(hero_button_rect(l.hero, false)),
                w,
            );
            assert_eq!(out.players, None);
        }
    }

    #[test]
    fn a_failed_profile_offers_retry_for_the_same_player() {
        let acct = account();
        let p = props(Some(&acct), None);
        let mut st = ProfileState::default();
        st.open("noteowl".into());
        st.fail("Can't reach the server".into());
        let best = profile_layout(content(1920.0)).best;
        let (retry, _) = crate::ui::kit::display::empty_button_rects(
            best,
            PROFILE_ERROR_TITLE,
            "Can't reach the server",
            Some("Retry"),
            None,
        );
        let out = click_pl(&mut PlayersState::new(), &st, &p, mid(retry), 1920.0);
        assert_eq!(out.players, Some(PlayersAction::Open("noteowl".into())));
    }

    /// Draw the Players tab or a profile in `kind` at `window`; returns the shape count.
    fn draw_players(
        pl: &mut PlayersState,
        pr: &ProfileState,
        p: &Props,
        kind: ThemeKind,
        window: f32,
    ) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = CommunityUi::default();
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(window, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(
                        &mut ui,
                        &mut ListState::new(),
                        pl,
                        pr,
                        Tab::Players,
                        p,
                        content(window),
                    );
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
    fn the_players_tab_and_the_profile_draw_in_every_theme_at_both_widths() {
        let signed = account();
        let other = Account {
            nickname: "noteowl".into(),
            public_key: "k".into(),
        };
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                let none = ProfileState::default();
                let p = props(Some(&signed), None);
                assert!(
                    draw_players(&mut players_state(), &none, &p, kind, w) > 100,
                    "rows {kind:?} {w}"
                );
                assert!(
                    draw_players(&mut PlayersState::new(), &none, &p, kind, w) > 30,
                    "loading {kind:?} {w}"
                );
                let mut empty = PlayersState::new();
                empty.apply_following(vec![]);
                empty.apply_feed(vec![]);
                empty.apply_results(String::new(), vec![]);
                assert!(
                    draw_players(&mut empty, &none, &p, kind, w) > 30,
                    "empty {kind:?} {w}"
                );
                let mut failed = PlayersState::new();
                failed.error = Some("Can't reach the server".into());
                assert!(
                    draw_players(&mut failed, &none, &props(None, None), kind, w) > 30,
                    "error {kind:?} {w}"
                );
                // A profile: loaded (someone else's and your own), loading, failed, no scores.
                assert!(
                    draw_players(
                        &mut PlayersState::new(),
                        &profile_of("velvetkeys", true),
                        &p,
                        kind,
                        w
                    ) > 60,
                    "profile {kind:?} {w}"
                );
                let own = props(Some(&other), None);
                assert!(
                    draw_players(
                        &mut PlayersState::new(),
                        &profile_of("noteowl", false),
                        &own,
                        kind,
                        w
                    ) > 60,
                    "own {kind:?} {w}"
                );
                let mut loading = ProfileState::default();
                loading.open("velvetkeys".into());
                assert!(
                    draw_players(&mut PlayersState::new(), &loading, &p, kind, w) > 10,
                    "profile loading {kind:?} {w}"
                );
                loading.fail("Can't reach the server".into());
                assert!(
                    draw_players(&mut PlayersState::new(), &loading, &p, kind, w) > 10,
                    "profile failed {kind:?} {w}"
                );
                let mut bare = profile_of("velvetkeys", false);
                bare.data.as_mut().unwrap().best.clear();
                assert!(
                    draw_players(&mut PlayersState::new(), &bare, &p, kind, w) > 10,
                    "no scores {kind:?} {w}"
                );
            }
        }
    }

    #[test]
    fn long_nicknames_and_titles_are_cut_in_rows_the_feed_and_the_profile() {
        let long = "a_nickname_of_20_chrs";
        let mut pl = players_state();
        pl.following.as_mut().unwrap()[0].nickname = long.into();
        pl.results[0].nickname = long.into();
        pl.feed.as_mut().unwrap()[0] =
            feed_item(long, Some(&"A very long title ".repeat(8)), 99_999, 1, 60);
        let signed = Account {
            nickname: long.into(),
            public_key: "k".into(),
        };
        let mut st = profile_of(long, false);
        st.data.as_mut().unwrap().best[0].song_title = Some("A very long title ".repeat(8));
        for w in [1920.0, 1440.0] {
            assert!(
                draw_players(
                    &mut pl,
                    &ProfileState::default(),
                    &props(Some(&signed), None),
                    ThemeKind::Dark,
                    w
                ) > 100
            );
            assert!(
                draw_players(
                    &mut PlayersState::new(),
                    &st,
                    &props(None, None),
                    ThemeKind::Light,
                    w
                ) > 60
            );
        }
    }

    #[test]
    fn the_account_pill_and_uploader_avatars_are_32_px_in_a_44_px_pill() {
        let h = lay(1920.0, Tab::Songs, &ListBody::Empty).header;
        let pill = pill_rect(h, "moonlit_keys");
        assert_eq!(pill.h, 44.0);
        assert_eq!((PILL_AVATAR, UPLOADER_AVATAR), (32.0, 32.0));
        assert!(PILL_PAD_LEFT * 2.0 + PILL_AVATAR <= pill.h + 0.01);
        let parts = row_parts(Rect::new(0.0, 0.0, 1700.0, ROW_H), true);
        assert_eq!(parts.uploader.h, 32.0);
    }

    fn render_png(
        l: &mut ListState,
        tab: Tab,
        p: &Props,
        kind: ThemeKind,
        window: f32,
    ) -> image::RgbaImage {
        render_png_with(
            l,
            &mut PlayersState::new(),
            &ProfileState::default(),
            tab,
            p,
            kind,
            window,
        )
    }

    fn render_png_with(
        l: &mut ListState,
        pl: &mut PlayersState,
        pr: &ProfileState,
        tab: Tab,
        p: &Props,
        kind: ThemeKind,
        window: f32,
    ) -> image::RgbaImage {
        render_png_over(l, pl, pr, tab, p, kind, window, &mut || {})
    }

    /// The page with `dialog` drawn over it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_png_over(
        l: &mut ListState,
        pl: &mut PlayersState,
        pr: &ProfileState,
        tab: Tab,
        p: &Props,
        kind: ThemeKind,
        window: f32,
        dialog: &mut dyn FnMut(),
    ) -> image::RgbaImage {
        render_ui(
            CommunityUi::default(),
            l,
            pl,
            pr,
            tab,
            p,
            kind,
            window,
            dialog,
        )
    }

    /// The My space tab showing `state`, with its open dialog.
    pub(in crate::scene::community) fn render_space(
        state: SpaceState,
        kind: ThemeKind,
        window: f32,
    ) -> image::RgbaImage {
        let signed = account();
        let ui = CommunityUi {
            space: state,
            ..CommunityUi::default()
        };
        let account = ui.space.signed_in.then_some(&signed);
        let mut l = list(ItemKind::Song);
        render_ui(
            ui,
            &mut l,
            &mut PlayersState::new(),
            &ProfileState::default(),
            Tab::Space,
            &props(account, None),
            kind,
            window,
            &mut || {},
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_ui(
        mut ui: CommunityUi,
        l: &mut ListState,
        pl: &mut PlayersState,
        pr: &ProfileState,
        tab: Tab,
        p: &Props,
        kind: ThemeKind,
        window: f32,
        dialog: &mut dyn FnMut(),
    ) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let shell = shell_layout(window);
        let device = crate::ui::shell::DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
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
                    crate::ui::shell::sidebar(
                        &shell,
                        crate::ui::shell::SidebarItem::Community,
                        &device,
                        &Default::default(),
                    );
                    crate::ui::shell::set_content_rect(Some(shell.content));
                    draw(&mut ui, l, pl, pr, tab, p, shell.content);
                    crate::scene::community::space_view::dialogs(&mut ui.space);
                    dialog();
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
            render_png(
                &mut songs,
                Tab::Songs,
                &props(Some(&signed), None),
                kind,
                1920.0,
            )
            .save(out.join(name))
            .unwrap();
        }
        let mut courses = list(ItemKind::Course);
        render_png(
            &mut courses,
            Tab::Courses,
            &props(Some(&signed), None),
            ThemeKind::HighContrast,
            1440.0,
        )
        .save(out.join("community-courses-rail-high_contrast.png"))
        .unwrap();
        let offline = ("Can't reach the server".to_string(), true);
        let mut empty = ListState::new();
        render_png(
            &mut empty,
            Tab::Songs,
            &props(Some(&signed), Some(&offline)),
            ThemeKind::Light,
            1920.0,
        )
        .save(out.join("community-offline-light.png"))
        .unwrap();
        let mut players = players_state();
        let mut songs = list(ItemKind::Song);
        render_png_with(
            &mut songs,
            &mut players,
            &ProfileState::default(),
            Tab::Players,
            &props(Some(&signed), None),
            ThemeKind::Light,
            1920.0,
        )
        .save(out.join("community-players-light.png"))
        .unwrap();
        render_png_with(
            &mut songs,
            &mut players,
            &profile_of("velvetkeys", true),
            Tab::Players,
            &props(Some(&signed), None),
            ThemeKind::Dark,
            1920.0,
        )
        .save(out.join("community-profile-dark.png"))
        .unwrap();

        // The dialogs, over the Songs tab.
        let mut over = |name: &str, dialog: &mut dyn FnMut()| {
            render_png_over(
                &mut songs,
                &mut PlayersState::new(),
                &ProfileState::default(),
                Tab::Songs,
                &props(Some(&signed), None),
                ThemeKind::Dark,
                1920.0,
                dialog,
            )
            .save(out.join(name))
            .unwrap();
        };
        let mut share = ShareForm::for_song(
            vec![1],
            &community_proto::api::ShareMeta {
                title: "Gymnop\u{e9}die No. 1".into(),
                subtitle: "Erik Satie".into(),
                difficulty: 2,
                tags: vec![],
                rights_confirmed: false,
            },
        );
        share.tags.type_in("calm, waltz", 0);
        share.rights = true;
        over("community-share-dark.png", &mut || {
            share_dialog(&mut share);
        });
        let mut nickname = NicknameForm::new();
        nickname.nick.type_in("velvetkeys", 0);
        nickname.error = Some("That nickname is taken".into());
        over("community-nickname-dark.png", &mut || {
            nickname_dialog(&mut nickname);
        });
        over("community-recovery-dark.png", &mut || {
            recovery_dialog("K7QF-2M9X-TR4D-88WN-PLQA-3VZ6-H2JC-9TEB-4UXD-7MNA-5RGY-2KWS-QH8F");
        });
        let mut course = ShareForm::for_course(
            "Five-finger warm-ups",
            "Six short lessons for both hands",
            crate::community::share::CourseShare {
                songs: (0..6)
                    .map(|i| {
                        (
                            std::path::PathBuf::from(format!("{i}.mid")),
                            "x".to_string(),
                        )
                    })
                    .collect(),
                ron: String::new(),
            },
        );
        course.difficulty = 1;
        course.rights = true;
        course.submitting = true;
        over("community-share-course-sending-dark.png", &mut || {
            share_dialog(&mut course);
        });
        let mut report = ReportForm::new(item("a", "Clair de Lune", "velvetkeys", 1));
        over("community-report-dark.png", &mut || {
            report_dialog(&mut report);
        });
    }

    fn plugin_list() -> ListState {
        use crate::scene::community::plugins::tests::item as plugin_item;
        let mut l = ListState::new();
        l.set_kind(ItemKind::LightPlugin);
        let items = vec![
            plugin_item("red", "Red Light Keys", "Light Keys", "lina", "blocks"),
            plugin_item("soft", "Colour Keys, soft", "Colour Keys", "theo", "code"),
            plugin_item("glow", "Glow strip", "Glow", "noteowl", "blocks"),
            plugin_item("any", "Every key, any colour", "", "brassbird", "code"),
        ];
        let page = ListPage {
            items,
            page: 0,
            has_more: false,
        };
        l.apply_page(
            ItemKind::LightPlugin,
            page,
            HashMap::from([("noteowl/glow".into(), 1), ("brassbird/any".into(), 2)]),
        );
        l
    }

    /// The Add dialog of "Colour Keys, soft" with its file fetched.
    fn add_form(update: bool) -> crate::scene::community::plugins::AddForm {
        use crate::scene::community::plugins::tests::{item as plugin_item, plugin};
        let mut form = crate::scene::community::plugins::AddForm::new(
            plugin_item("soft", "Colour Keys, soft", "Colour Keys", "theo", "code"),
            update,
        );
        form.receive(
            "theo/soft",
            plugin("soft", "Colour Keys, soft", "Colour Keys", true).to_text(),
        );
        form
    }

    fn share_form_of(key: &str, server: bool) -> crate::scene::community::plugins::PluginShareForm {
        use crate::scene::community::plugins::tests::plugin;
        let p = plugin("colour-keys-61", "Colour Keys 61", "Colour Keys", false);
        crate::scene::community::plugins::PluginShareForm::new(key.into(), p, server)
    }

    /// The plug-in page and its dialogs hold the app's copy whole at every text size.
    #[test]
    fn the_light_plugin_screens_keep_their_copy_whole_at_every_text_size() {
        use crate::scene::community::plugins_view::{add_dialog, plugin_share_dialog};
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_cut, texts_overlapping,
        };
        let signed = account();
        let supplied = [
            "Red Light Keys",
            "Colour Keys, soft",
            "Glow strip",
            "Every key, any colour",
            "Colour Keys 61",
        ];
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for window in [1920.0, 1440.0] {
                let mut report = |state: &str, texts: Vec<crate::gfx::record::Drawn>| {
                    let overlaps = if state == "list" {
                        Vec::new()
                    } else {
                        texts_overlapping(&texts)
                    };
                    for p in texts_cut(&texts, &supplied).into_iter().chain(overlaps) {
                        problems.push(format!("{state} at {pct}% and {window}: {p}"));
                    }
                };
                let mut l = plugin_list();
                report(
                    "list",
                    drawn_at_scale(pct, || {
                        draw(
                            &mut CommunityUi::default(),
                            &mut l,
                            &mut PlayersState::new(),
                            &ProfileState::default(),
                            Tab::Plugins,
                            &props(Some(&signed), None),
                            content(window),
                        );
                    }),
                );
                let mut add = add_form(false);
                report(
                    "add",
                    drawn_at_scale(pct, || {
                        add_dialog(&mut add);
                    }),
                );
                let mut failed = add_form(true);
                failed.error = Some("Can't reach the server".into());
                report(
                    "add failed",
                    drawn_at_scale(pct, || {
                        add_dialog(&mut failed);
                    }),
                );
                for (name, key, server) in [
                    ("share", "mine", true),
                    ("share copy", "lina@mine", true),
                    ("share offline", "mine", false),
                ] {
                    let mut form = share_form_of(key, server);
                    report(
                        name,
                        drawn_at_scale(pct, || {
                            plugin_share_dialog(&mut form);
                        }),
                    );
                }
            }
        }
        assert_no_problems("Light plug-ins", problems);
    }

    /// `PLUGIN_PNG_DIR=/some/dir cargo test -p neothesia write_plugin_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_plugin_pngs() {
        use crate::scene::community::plugins_view::{add_dialog, plugin_share_dialog};
        let out = std::env::var_os("PLUGIN_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set PLUGIN_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let signed = account();
        let shot = |name: &str,
                    l: &mut ListState,
                    server: bool,
                    kind: ThemeKind,
                    dialog: &mut dyn FnMut()| {
            let p = Props {
                server,
                ..props(Some(&signed), None)
            };
            render_png_over(
                l,
                &mut PlayersState::new(),
                &ProfileState::default(),
                Tab::Plugins,
                &p,
                kind,
                1920.0,
                dialog,
            )
            .save(out.join(name))
            .unwrap();
        };
        let dark = ThemeKind::Dark;
        let mut l = plugin_list();
        shot("community-list-dark.png", &mut l, true, dark, &mut || {});
        let mut add = add_form(false);
        shot("community-add-dark.png", &mut l, true, dark, &mut || {
            add_dialog(&mut add);
        });
        add.show_code = true;
        shot("community-code-dark.png", &mut l, true, dark, &mut || {
            add_dialog(&mut add);
        });
        let mut share = share_form_of("colour-keys-61", true);
        shot("share-dark.png", &mut l, true, dark, &mut || {
            plugin_share_dialog(&mut share);
        });
        let mut offline = share_form_of("colour-keys-61", false);
        let light = ThemeKind::Light;
        shot(
            "share-no-server-light.png",
            &mut ListState::new(),
            false,
            light,
            &mut || {
                plugin_share_dialog(&mut offline);
            },
        );
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let signed = account();
        let mut songs = list(ItemKind::Song);
        let mut courses = list(ItemKind::Course);
        vec![
            (
                "community-130-dark.png",
                render_png(
                    &mut songs,
                    Tab::Songs,
                    &props(Some(&signed), None),
                    ThemeKind::Dark,
                    1920.0,
                ),
            ),
            (
                "community-130-rail-dark.png",
                render_png(
                    &mut courses,
                    Tab::Courses,
                    &props(Some(&signed), None),
                    ThemeKind::Dark,
                    1440.0,
                ),
            ),
        ]
    }
}
