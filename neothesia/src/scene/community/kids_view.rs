//! Drawing of the "For kids" tab: the filters, the rows and the Add dialog. Pure of
//! `Context`; the state is in `kids_list.rs` and `kids_add.rs`.

use community_proto::api::ItemSummary;
use kids_pack::Pack;
use neothesia_core::design::studio::{TextStyle, radius, space, text_scale};

use super::kids_add::{AddAct, AddDialog, AddState};
use super::kids_list::{KidsChip, KidsList, KidsStatus, age_label, by_line, picture_of};
use super::view::{error_lines, error_row_h, paint_error_row};
use crate::gfx::{
    draw_circle, draw_circle_lines, draw_rounded_rectangle, draw_rounded_rectangle_lines,
    draw_styled, draw_styled_ellipsized, text_width, wrap_lines,
};
use crate::scene::kids::{pack_stone_icon, pack_tile, stone_color};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::containers::{scroll_area_on, scroll_to};
use crate::ui::kit::display::{ChipTone, tone_color, tone_fill};
use crate::ui::kit::form::{form_modal_bare, form_modal_bare_rect};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::progress::spinner;
use crate::ui::kit::toggle::{filter_chip, filter_chip_width};
use crate::ui::layout::Rect;
use crate::ui::shell::content_rect;
use crate::ui::theme::{c, theme};

const CHIP_H: f32 = 48.0;
const CHIP_GAP: f32 = space::S12;

const ROW_H: f32 = 112.0;
const ROW_GAP: f32 = space::S12;
const ROW_PAD: f32 = space::S16;
const TILE: f32 = 80.0;
const AGE_H: f32 = 40.0;
const BUTTON_H: f32 = 56.0;
const MORE: f32 = 44.0;
const SCROLL_GUTTER: f32 = 14.0;

const DIALOG_W: f32 = 860.0;
const HEAD_TILE: f32 = 96.0;
const STONE: f32 = 104.0;
const STONE_GAP: f32 = 18.0;
/// The children scroll past this height.
const CHILDREN_MAX_H: f32 = 228.0;
const CHECK_ICON: f32 = 28.0;
pub const TAP_HINT: &str = "Tap a stone to hear it";
pub const WHICH_CHILD: &str = "For which child?";
pub const ONLY_NOTES: &str = "Only notes and built-in pictures. Your child never sees a text or \
     an image from a stranger.";

fn id(name: &str) -> WidgetId {
    WidgetId::new("community-kids").with(name)
}

// ---------------------------------------------------------------- filters

/// The width of the row of filters.
pub fn chips_width() -> f32 {
    let chips: f32 = KidsChip::ALL
        .iter()
        .map(|c| filter_chip_width(c.label()))
        .sum();
    chips + (KidsChip::ALL.len() - 1) as f32 * CHIP_GAP
}

pub fn chips_height() -> f32 {
    CHIP_H.max(TextStyle::BodyStrong.spec().line_height + space::S16)
}

/// Where each filter goes; they wrap when the row is too narrow.
pub fn chip_rects(area: Rect) -> Vec<Rect> {
    let h = chips_height();
    let (mut x, mut y) = (area.x, area.y);
    KidsChip::ALL
        .iter()
        .map(|chip| {
            let w = filter_chip_width(chip.label());
            if x > area.x && x + w > area.right() + 0.5 {
                x = area.x;
                y += h + CHIP_GAP;
            }
            let r = Rect::new(x, y, w, h);
            x += w + CHIP_GAP;
            r
        })
        .collect()
}

pub fn chips(area: Rect, current: KidsChip) -> Option<KidsChip> {
    let mut picked = None;
    for (chip, rect) in KidsChip::ALL.into_iter().zip(chip_rects(area)) {
        if filter_chip(
            id("chip").with(chip.label()),
            rect,
            chip.label(),
            chip == current,
        )
        .clicked
        {
            picked = Some(chip);
        }
    }
    picked
}

// ---------------------------------------------------------------- rows

/// What a click on a row asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum RowClick {
    Open(ItemSummary),
    More(ItemSummary, Rect),
}

pub fn row_h() -> f32 {
    let text = TextStyle::BodyStrong.spec().line_height + TextStyle::Small.spec().line_height;
    ROW_H.max(text + space::S32)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowParts {
    pub tile: Rect,
    pub text: Rect,
    pub age: Rect,
    pub action: Rect,
    pub more: Rect,
}

fn status_props(status: KidsStatus) -> ButtonProps<'static> {
    let (label, icon) = match status {
        KidsStatus::Add => ("Add", None),
        KidsStatus::Added => ("Added", Some(Icon::Check)),
        KidsStatus::Update => ("Update", Some(Icon::Retry)),
    };
    ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        icon,
        ..ButtonProps::default()
    }
}

/// The action column is as wide as its widest word, so rows line up.
fn action_w() -> f32 {
    [KidsStatus::Add, KidsStatus::Added, KidsStatus::Update]
        .into_iter()
        .map(|s| button_width(&status_props(s)))
        .fold(124.0, f32::max)
}

fn age_w() -> f32 {
    text_width("6 and up", TextStyle::Small) + 2.0 * space::S16
}

pub fn row_parts(row: Rect) -> RowParts {
    let mid = row.y + row.h / 2.0;
    let col = |right: f32, w: f32, h: f32| Rect::new(right - w, mid - h / 2.0, w, h);
    let more = col(row.right() - ROW_PAD, MORE, MORE);
    let action = col(more.x - space::S12, action_w(), BUTTON_H);
    let age_h = AGE_H.max(TextStyle::Small.spec().line_height + space::S8);
    let age = col(action.x - space::S20, age_w(), age_h);
    let tile = Rect::new(row.x + ROW_PAD, mid - TILE / 2.0, TILE, TILE);
    let x = tile.right() + space::S20;
    let text = Rect::new(x, row.y, (age.x - space::S20 - x).max(0.0), row.h);
    RowParts {
        tile,
        text,
        age,
        action,
        more,
    }
}

/// The rows of the list, scrolling inside `view`.
pub fn rows(list: &mut KidsList, view: Rect) -> Option<RowClick> {
    let p = theme();
    let scroll = id("scroll");
    if std::mem::take(&mut list.scroll_top) {
        scroll_to(scroll, 0.0);
    }
    let n = list.items.len();
    let content_h = (n as f32 * (row_h() + ROW_GAP) - ROW_GAP).max(0.0);
    let w = if content_h > view.h {
        (view.w - SCROLL_GUTTER).max(0.0)
    } else {
        view.w
    };
    let mut click = None;
    scroll_area_on(scroll, view, content_h, p.surface, |content| {
        for (i, item) in list.items.iter().enumerate() {
            let y = content.y + i as f32 * (row_h() + ROW_GAP);
            let rect = Rect::new(content.x, y, w, row_h());
            if let Some(c) = row(item, list.status(item), rect) {
                click = Some(c);
            }
        }
    });
    click
}

fn row(item: &ItemSummary, status: KidsStatus, rect: Rect) -> Option<RowClick> {
    let p = theme();
    let parts = row_parts(rect);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        c(p.surface_raised),
    );
    pack_tile(parts.tile, picture_of(&item.tags), radius::CARD);
    let t = parts.text;
    let title_h = TextStyle::BodyStrong.spec().line_height;
    let top = t.y + (t.h - title_h - TextStyle::Small.spec().line_height) / 2.0;
    draw_styled_ellipsized(&item.title, t.x, top, t.w, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(
        &by_line(item),
        t.x,
        top + title_h,
        t.w,
        TextStyle::Small,
        c(p.text_muted),
    );
    if let Some(age) = age_label(&item.tags) {
        let a = parts.age;
        draw_rounded_rectangle(a.x, a.y, a.w, a.h, radius::FULL, c(p.track));
        draw_styled(
            &age,
            a.x + (a.w - text_width(&age, TextStyle::Small)) / 2.0,
            a.y + (a.h - TextStyle::Small.spec().line_height) / 2.0,
            TextStyle::Small,
            c(p.text),
        );
    }

    let mut click = None;
    let action = id("action").with(item.id.as_str());
    let a = parts.action;
    if status == KidsStatus::Added {
        if added_button(action, a) {
            click = Some(RowClick::Open(item.clone()));
        }
    } else if button(action, a, &status_props(status)).clicked {
        click = Some(RowClick::Open(item.clone()));
    }
    let more = id("more").with(item.id.as_str());
    if icon_button(
        more,
        parts.more,
        Icon::More,
        "More actions",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        click = Some(RowClick::More(item.clone(), parts.more));
    }
    click
}

/// "Added" in the success tone. It still opens the dialog, to add it for another child.
fn added_button(id: WidgetId, r: Rect) -> bool {
    let res = interact(id, r, true, true);
    let tone = tone_color(ChipTone::Success);
    draw_rounded_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        radius::CONTROL,
        tone_fill(ChipTone::Success),
    );
    if res.hovered {
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CONTROL, 1.0, tone);
    }
    let style = TextStyle::BodyStrong;
    let w = 18.0 + space::S8 + text_width("Added", style);
    let x = r.x + (r.w - w) / 2.0;
    draw_icon(Icon::Check, x + 9.0, r.y + r.h / 2.0, 18.0, tone);
    draw_styled(
        "Added",
        x + 18.0 + space::S8,
        r.y + (r.h - style.spec().line_height) / 2.0,
        style,
        tone,
    );
    if res.visual.focused {
        paint_focus_ring(r, radius::CONTROL, c(theme().surface_raised));
    }
    res.clicked
}

// ---------------------------------------------------------------- the dialog

#[derive(Debug, Clone, PartialEq)]
pub struct AddRects {
    pub tile: Rect,
    /// The line over the stones, or where the state is shown while there are none.
    pub hint: Rect,
    pub stones: Vec<Rect>,
    pub which: Rect,
    pub children: Rect,
    pub note: Rect,
    pub primary: Rect,
    pub report: Option<Rect>,
    pub cancel: Rect,
    pub height: f32,
}

/// What the middle of the dialog holds.
pub enum AddBody {
    Loading,
    Failed {
        error_h: f32,
        retry: bool,
    },
    Ready {
        stones: usize,
        children_h: f32,
        note_lines: usize,
    },
}

fn plain(label: &str, kind: ButtonKind) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

/// `primary` is the main button's words; there is none while loading, or when asking again
/// is no use. `report` is false for one's own.
pub fn add_rects(body: Rect, mid: &AddBody, primary: &str, report: bool) -> AddRects {
    let label_h = TextStyle::BodyStrong.spec().line_height;
    let tile = Rect::new(body.x, body.y, HEAD_TILE, HEAD_TILE);
    let mut y = tile.bottom() + space::S24;
    let none = Rect::new(body.x, y, 0.0, 0.0);
    let hint;
    let (mut which, mut children, mut note) = (none, none, none);
    let mut stones = Vec::new();
    let mut has_primary = true;
    match *mid {
        AddBody::Loading => {
            hint = Rect::new(body.x, y, body.w, STONE);
            y = hint.bottom() + space::S24;
            has_primary = false;
        }
        AddBody::Failed { error_h, retry } => {
            hint = Rect::new(body.x, y, body.w, error_h);
            y = hint.bottom() + space::S24;
            has_primary = retry;
        }
        AddBody::Ready {
            stones: n,
            children_h,
            note_lines,
        } => {
            hint = Rect::new(body.x, y, body.w, label_h);
            y = hint.bottom() + space::S12;
            let gaps = n.saturating_sub(1) as f32;
            let side = STONE.min((body.w - gaps * STONE_GAP) / n.max(1) as f32);
            stones = (0..n)
                .map(|i| Rect::new(body.x + i as f32 * (side + STONE_GAP), y, side, side))
                .collect();
            y += side + space::S24;
            which = Rect::new(body.x, y, body.w, label_h);
            y = which.bottom() + space::S12;
            children = Rect::new(
                body.x,
                y,
                body.w,
                children_h.min(CHILDREN_MAX_H * text_scale()),
            );
            y = children.bottom() + space::S24;
            let line = TextStyle::Body.spec().line_height;
            note = Rect::new(body.x, y, body.w, note_lines as f32 * line);
            y = note.bottom() + space::S24;
        }
    }
    let mut x = body.x;
    let mut next = |w: f32| {
        let r = Rect::new(x, y, w, BUTTON_H);
        x += w + space::S16;
        r
    };
    let primary = if has_primary {
        next(button_width(&plain(primary, ButtonKind::Primary)).max(180.0))
    } else {
        none
    };
    let report = report.then(|| next(button_width(&plain("Report", ButtonKind::Secondary))));
    let cancel = next(button_width(&plain("Cancel", ButtonKind::Secondary)));
    AddRects {
        tile,
        hint,
        stones,
        which,
        children,
        note,
        primary,
        report,
        cancel,
        height: y + BUTTON_H - body.y,
    }
}

fn stone_button(wid: WidgetId, r: Rect, pack: &Pack, i: usize, playing: bool) -> bool {
    let p = theme();
    let res = interact(wid, r, true, true);
    let (cx, cy, rad) = (r.x + r.w / 2.0, r.y + r.h / 2.0, r.w / 2.0);
    draw_circle(cx, cy, rad, stone_color(i));
    let stone = &pack.stones[i];
    pack_stone_icon(
        stone.activity,
        &stone.notes,
        cx,
        cy,
        r.w * 0.65,
        c(p.on_accent),
    );
    if playing {
        draw_circle_lines(cx, cy, rad + 5.0, 3.0, c(p.text));
    }
    if res.visual.focused {
        paint_focus_ring(r, radius::FULL, c(p.surface_raised));
    }
    res.clicked
}

/// Draw the dialog over the page. Returns what was clicked.
pub fn add_dialog(dialog: &mut AddDialog) -> Option<AddAct> {
    let body_w = form_modal_bare_rect(content_rect(), DIALOG_W, 0.0).w - 2.0 * space::S32;
    let (label, enabled) = dialog.primary();
    let note = wrap_lines(
        ONLY_NOTES,
        TextStyle::Body,
        body_w - CHECK_ICON - space::S12,
        None,
    );
    let (error, mid, label) = match &dialog.state {
        AddState::Loading => (None, AddBody::Loading, label),
        AddState::Failed { message, retry } => {
            let lines = error_lines(message, body_w);
            let mid = AddBody::Failed {
                error_h: error_row_h(lines.len()),
                retry: *retry,
            };
            (Some(lines), mid, "Try again".to_string())
        }
        AddState::Ready(pack) => {
            let mid = AddBody::Ready {
                stones: pack.stones.len(),
                children_h: dialog.chooser.height(body_w),
                note_lines: note.len(),
            };
            (None, mid, label)
        }
    };
    let report = !dialog.own && !matches!(dialog.state, AddState::Failed { retry: false, .. });
    let height = add_rects(Rect::new(0.0, 0.0, body_w, 0.0), &mid, &label, report).height;
    let wid = id("add");
    let mut act = None;
    let res = form_modal_bare(wid, DIALOG_W, true, height, |body| {
        let p = theme();
        let r = add_rects(body, &mid, &label, report);
        head(dialog, r.tile, body.right());
        match &dialog.state {
            AddState::Loading => {
                let cy = r.hint.y + r.hint.h / 2.0;
                spinner(r.hint.x + 20.0, cy, 40.0, ChipTone::Accent);
                draw_styled(
                    "Loading...",
                    r.hint.x + 56.0,
                    cy - TextStyle::Body.spec().line_height / 2.0,
                    TextStyle::Body,
                    c(p.text_muted),
                );
            }
            AddState::Failed { retry, .. } => {
                if let Some(lines) = &error {
                    paint_error_row(r.hint, lines);
                }
                if *retry
                    && button(
                        wid.with("retry"),
                        r.primary,
                        &plain(&label, ButtonKind::Primary),
                    )
                    .clicked
                {
                    act = Some(AddAct::Retry);
                }
            }
            AddState::Ready(pack) => {
                draw_styled(
                    TAP_HINT,
                    r.hint.x,
                    r.hint.y,
                    TextStyle::BodyStrong,
                    c(p.text),
                );
                for (i, rect) in r.stones.iter().enumerate() {
                    let playing = dialog.tune.stone == Some(i);
                    if stone_button(wid.with("stone").with(i), *rect, pack, i, playing) {
                        act = Some(AddAct::Stone(i));
                    }
                }
                draw_styled(
                    WHICH_CHILD,
                    r.which.x,
                    r.which.y,
                    TextStyle::BodyStrong,
                    c(p.text),
                );
                let wanted = dialog.chooser.height(r.children.w);
                if wanted > r.children.h + 0.5 {
                    let chooser = &mut dialog.chooser;
                    let w = r.children.w - SCROLL_GUTTER;
                    let h = chooser.height(w);
                    scroll_area_on(
                        wid.with("children"),
                        r.children,
                        h,
                        p.surface_raised,
                        |area| {
                            chooser.draw(wid.with("child"), Rect::new(area.x, area.y, w, h));
                        },
                    );
                } else {
                    dialog.chooser.draw(wid.with("child"), r.children);
                }
                draw_icon(
                    Icon::Check,
                    r.note.x + CHECK_ICON / 2.0,
                    r.note.y + TextStyle::Body.spec().line_height / 2.0,
                    CHECK_ICON,
                    tone_color(ChipTone::Success),
                );
                let line = TextStyle::Body.spec().line_height;
                for (i, text) in note.iter().enumerate() {
                    draw_styled(
                        text,
                        r.note.x + CHECK_ICON + space::S12,
                        r.note.y + i as f32 * line,
                        TextStyle::Body,
                        c(p.text_muted),
                    );
                }
                let props = ButtonProps {
                    enabled,
                    ..plain(&label, ButtonKind::Primary)
                };
                if button(wid.with("primary"), r.primary, &props).clicked {
                    act = Some(AddAct::Add);
                }
            }
        }
        if let Some(rect) = r.report
            && button(
                wid.with("report"),
                rect,
                &plain("Report", ButtonKind::Secondary),
            )
            .clicked
        {
            act = Some(AddAct::Report);
        }
        if button(
            wid.with("cancel"),
            r.cancel,
            &plain("Cancel", ButtonKind::Secondary),
        )
        .clicked
        {
            act = Some(AddAct::Cancel);
        }
    });
    if res.dismissed {
        act = Some(AddAct::Cancel);
    }
    act
}

fn head(dialog: &AddDialog, tile: Rect, right: f32) {
    let p = theme();
    let item = &dialog.item;
    pack_tile(tile, picture_of(&item.tags), radius::CARD);
    let x = tile.right() + space::S20;
    let h2 = TextStyle::H2.spec().line_height;
    let top = tile.y + (tile.h - h2 - TextStyle::Body.spec().line_height) / 2.0;
    draw_styled_ellipsized(&item.title, x, top, right - x, TextStyle::H2, c(p.text));
    draw_styled_ellipsized(
        &by_line(item),
        x,
        top + h2,
        right - x,
        TextStyle::Body,
        c(p.text_muted),
    );
}
