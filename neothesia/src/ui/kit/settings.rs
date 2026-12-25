//! Settings building blocks: rows with a control slot, the settings card, radio tiles with a
//! preview, and the step strip of the mic calibration flow.

use neothesia_core::design::studio::{TextStyle, radius, size};

use super::button::{lerp, with_alpha};
use super::display::{CHIP_H, ChipTone, chip, chip_width, paint_card};
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    draw_circle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_wrapped,
    ellipsize, text_width, wrap_lines,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const DISABLED_ALPHA: f32 = 0.4;

// ---------------------------------------------------------------- setting row

const ROW_PAD_Y: f32 = 16.0;
const ROW_MIN_H: f32 = 72.0;
const ROW_GAP: f32 = 24.0;
const LEAD_BOX: f32 = 48.0;
const LEAD_GAP: f32 = 16.0;
const LEAD_ICON: f32 = 24.0;
const HELP_GAP: f32 = 2.0;

/// How a row's leading box is painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LeadStyle {
    /// An accent tile with the icon in the accent tone.
    #[default]
    Accent,
    /// A raised grey tile with the icon in the muted tone, for things that are not the player's.
    Neutral,
    /// The room of the box and nothing painted: the caller paints something there (an avatar,
    /// see [`setting_row_lead`]). `leading` must be set, with any icon.
    Reserved,
}

#[derive(Clone, Copy, Debug)]
pub struct SettingRow<'a> {
    pub title: &'a str,
    pub help: Option<&'a str>,
    pub leading: Option<Icon>,
    pub lead: LeadStyle,
    /// The width of the control slot on the right; 0 for a row without a control.
    pub control_w: f32,
    /// The first row of a card has no hairline above it.
    pub first: bool,
    pub enabled: bool,
    /// Height of content the caller paints under the help (a preview), 12 px below it; see
    /// [`setting_row_extra`]. The row grows by it.
    pub extra_h: f32,
}

impl Default for SettingRow<'_> {
    fn default() -> Self {
        SettingRow {
            title: "",
            help: None,
            leading: None,
            lead: LeadStyle::Accent,
            control_w: 0.0,
            first: false,
            enabled: true,
            extra_h: 0.0,
        }
    }
}

const EXTRA_GAP: f32 = 12.0;

/// The width of the title and help column in a row `w` wide.
fn text_width_of(props: &SettingRow, w: f32) -> f32 {
    let lead = if props.leading.is_some() {
        LEAD_BOX + LEAD_GAP
    } else {
        0.0
    };
    let ctl = if props.control_w > 0.0 {
        props.control_w + ROW_GAP
    } else {
        0.0
    };
    (w - lead - ctl).max(0.0)
}

fn help_lines(props: &SettingRow, w: f32) -> Vec<String> {
    props.help.map_or_else(Vec::new, |h| {
        wrap_lines(h, TextStyle::Small, text_width_of(props, w), None)
    })
}

/// The height of the title and wrapped help.
fn text_block_h(props: &SettingRow, w: f32) -> f32 {
    let help = help_lines(props, w).len() as f32;
    let help_h = if help > 0.0 {
        HELP_GAP + help * TextStyle::Small.spec().line_height
    } else {
        0.0
    };
    let extra = if props.extra_h > 0.0 {
        EXTRA_GAP + props.extra_h
    } else {
        0.0
    };
    TextStyle::BodyStrong.spec().line_height + help_h + extra
}

/// Where the caller paints the `extra_h` content of a row drawn in `rect`: under the help, as
/// wide as the text column.
pub fn setting_row_extra(rect: Rect, props: &SettingRow) -> Rect {
    let top = rect.y + (rect.h - text_block_h(props, rect.w)) / 2.0;
    let help = help_lines(props, rect.w).len() as f32;
    let help_h = if help > 0.0 {
        HELP_GAP + help * TextStyle::Small.spec().line_height
    } else {
        0.0
    };
    let lead = if props.leading.is_some() {
        LEAD_BOX + LEAD_GAP
    } else {
        0.0
    };
    Rect::new(
        rect.x + lead,
        top + TextStyle::BodyStrong.spec().line_height + help_h + EXTRA_GAP,
        text_width_of(props, rect.w),
        props.extra_h,
    )
}

/// The row height at width `w`: the wrapped help grows it; at least 72, with 16 px above and below.
pub fn setting_row_height(props: &SettingRow, w: f32) -> f32 {
    let content = text_block_h(props, w).max(if props.leading.is_some() {
        LEAD_BOX
    } else {
        0.0
    });
    (content + 2.0 * ROW_PAD_Y).max(ROW_MIN_H)
}

/// The leading box of a row drawn in `rect`: where a [`LeadStyle::Reserved`] row's caller paints.
pub fn setting_row_lead(rect: Rect) -> Rect {
    Rect::new(
        rect.x,
        rect.y + (rect.h - LEAD_BOX) / 2.0,
        LEAD_BOX,
        LEAD_BOX,
    )
}

/// The control slot of a row: right-aligned, `control_w` wide, 44 px high, vertically centred.
pub fn setting_row_control(rect: Rect, props: &SettingRow) -> Rect {
    Rect::new(
        rect.right() - props.control_w,
        rect.y + (rect.h - size::HIT_MIN) / 2.0,
        props.control_w,
        size::HIT_MIN,
    )
}

/// Draw a settings row in `rect` and return the rect of its control (see
/// [`setting_row_control`]). The row itself is not interactive.
pub fn setting_row(_id: WidgetId, rect: Rect, props: &SettingRow) -> Rect {
    let p = theme();
    let alpha = if props.enabled { 1.0 } else { DISABLED_ALPHA };
    if !props.first {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            1.0,
            0.0,
            with_alpha(c(p.border), alpha),
        );
    }
    let mut x = rect.x;
    if let Some(icon) = props.leading {
        let by = rect.y + (rect.h - LEAD_BOX) / 2.0;
        let (tile, tint) = match props.lead {
            LeadStyle::Accent => (Some(p.accent_soft), p.accent_text),
            LeadStyle::Neutral => (Some(p.surface_raised), p.text_muted),
            LeadStyle::Reserved => (None, p.text),
        };
        if let Some(tile) = tile {
            draw_rounded_rectangle(
                x,
                by,
                LEAD_BOX,
                LEAD_BOX,
                radius::CONTROL,
                with_alpha(c(tile), alpha),
            );
            draw_icon(
                icon,
                x + LEAD_BOX / 2.0,
                by + LEAD_BOX / 2.0,
                LEAD_ICON,
                with_alpha(c(tint), alpha),
            );
        }
        x += LEAD_BOX + LEAD_GAP;
    }
    let text_w = text_width_of(props, rect.w);
    let mut y = rect.y + (rect.h - text_block_h(props, rect.w)) / 2.0;
    let title = ellipsize(props.title, TextStyle::BodyStrong, text_w);
    draw_styled(
        &title,
        x,
        y,
        TextStyle::BodyStrong,
        with_alpha(c(p.text), alpha),
    );
    y += TextStyle::BodyStrong.spec().line_height + HELP_GAP;
    if let Some(help) = props.help {
        draw_wrapped(
            help,
            x,
            y,
            text_w,
            TextStyle::Small,
            with_alpha(c(p.text_muted), alpha),
            None,
        );
    }
    setting_row_control(rect, props)
}

// ---------------------------------------------------------------- settings card

const CARD_PAD_TOP: f32 = 20.0;
const CARD_PAD_X: f32 = 28.0;
const CARD_PAD_BOTTOM: f32 = 12.0;
const CARD_HEADER_H: f32 = 44.0;
const CARD_HEADER_GAP: f32 = 4.0;

/// The width of the content of a card `card_w` wide.
pub fn settings_card_content_w(card_w: f32) -> f32 {
    (card_w - 2.0 * CARD_PAD_X).max(0.0)
}

/// The height of a card whose rows and tiles take `content_h`.
pub fn settings_card_height(content_h: f32) -> f32 {
    CARD_PAD_TOP + CARD_HEADER_H + CARD_HEADER_GAP + content_h + CARD_PAD_BOTTOM
}

/// Where the rows and tiles go in a card at `rect`, below its header.
pub fn settings_card_content(rect: Rect) -> Rect {
    let top = rect.y + CARD_PAD_TOP + CARD_HEADER_H + CARD_HEADER_GAP;
    Rect::new(
        rect.x + CARD_PAD_X,
        top,
        settings_card_content_w(rect.w),
        (rect.bottom() - CARD_PAD_BOTTOM - top).max(0.0),
    )
}

/// A card with an overline title (in a 44 px header, as in the boards); returns the content
/// rect, where rows and tiles go.
pub fn settings_card(rect: Rect, overline: &str) -> Rect {
    let p = theme();
    paint_card(rect, true);
    let inner_w = settings_card_content_w(rect.w);
    let header_y = rect.y + CARD_PAD_TOP;
    let line_h = TextStyle::Overline.spec().line_height;
    let title = ellipsize(overline, TextStyle::Overline, inner_w);
    draw_styled(
        &title,
        rect.x + CARD_PAD_X,
        header_y + (CARD_HEADER_H - line_h) / 2.0,
        TextStyle::Overline,
        c(p.text_muted),
    );
    settings_card_content(rect)
}

// ---------------------------------------------------------------- choice tile

const TILE_PAD: f32 = 12.0;
const TILE_GAP: f32 = 12.0;
const BADGE_D: f32 = 28.0;
const BADGE_INSET: f32 = 10.0;
/// Between a tile's label and its tag.
const TAG_GAP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileLayout {
    /// Where the preview is painted.
    pub preview: Rect,
    /// The top of the label row, a line high (a tag chip is centred on it).
    pub label_y: f32,
    /// The check badge, only on a selected tile.
    pub badge: Option<Rect>,
}

/// The height of the label row of a tile.
fn label_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height
}

/// The height of a tile for a preview `preview_h` high.
pub fn choice_tile_height(preview_h: f32) -> f32 {
    TILE_PAD + preview_h + TILE_GAP + label_h().max(CHIP_H) + TILE_PAD
}

pub fn choice_tile_layout(rect: Rect, selected: bool) -> TileLayout {
    let row_h = label_h().max(CHIP_H);
    let preview_h = (rect.h - 2.0 * TILE_PAD - TILE_GAP - row_h).max(0.0);
    let preview = Rect::new(
        rect.x + TILE_PAD,
        rect.y + TILE_PAD,
        (rect.w - 2.0 * TILE_PAD).max(0.0),
        preview_h,
    );
    let badge = selected.then(|| {
        Rect::new(
            preview.right() - BADGE_INSET - BADGE_D,
            preview.y + BADGE_INSET,
            BADGE_D,
            BADGE_D,
        )
    });
    TileLayout {
        preview,
        label_y: preview.bottom() + TILE_GAP + (row_h - label_h()) / 2.0,
        badge,
    }
}

/// A radio tile in a given visual state; `paint_preview` gets the preview rect.
pub fn paint_choice_tile(
    rect: Rect,
    visual: Visual,
    label: &str,
    tag: Option<&str>,
    selected: bool,
    paint_preview: impl FnOnce(Rect),
) {
    let p = theme();
    let lay = choice_tile_layout(rect, selected);
    let bg = lerp(c(p.surface), c(p.surface_hover), visual.hover);
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD - 2.0, bg);
    if selected {
        let r = rect.inset(1.0);
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD - 3.0, 2.0, c(p.accent));
    } else {
        let r = rect.inset(0.5);
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD - 2.5, 1.0, c(p.border));
    }
    paint_preview(lay.preview);
    if let Some(b) = lay.badge {
        draw_circle(b.x + b.w / 2.0, b.y + b.h / 2.0, b.w / 2.0, c(p.accent));
        draw_icon(
            Icon::Check,
            b.x + b.w / 2.0,
            b.y + b.h / 2.0,
            18.0,
            c(p.on_accent),
        );
    }
    let inner_w = lay.preview.w;
    let mut label_w = inner_w;
    // The label comes first: a tag that would cut it short is left out.
    if let Some(tag) = tag {
        let w = chip_width(tag, false);
        if text_width(label, TextStyle::BodyStrong) + TAG_GAP + w <= inner_w {
            let cy = lay.label_y + label_h() / 2.0;
            chip(
                (lay.preview.right() - w, cy - CHIP_H / 2.0),
                tag,
                ChipTone::Neutral,
                false,
            );
            label_w = (inner_w - w - TAG_GAP).max(0.0);
        }
    }
    let text = ellipsize(label, TextStyle::BodyStrong, label_w);
    draw_styled(
        &text,
        lay.preview.x,
        lay.label_y,
        TextStyle::BodyStrong,
        c(p.text),
    );
    if visual.focused {
        paint_focus_ring(rect, radius::CARD - 2.0, c(p.surface));
    }
}

/// An interactive radio tile; `clicked` means the user chose it.
pub fn choice_tile(
    id: WidgetId,
    rect: Rect,
    label: &str,
    tag: Option<&str>,
    selected: bool,
    paint_preview: impl FnOnce(Rect),
) -> Response {
    let mut res = interact(id, rect, true, true);
    res.visual.selected = selected;
    paint_choice_tile(rect, res.visual, label, tag, selected, paint_preview);
    res
}

// ---------------------------------------------------------------- step strip

const STEP_H: f32 = 8.0;
const STEP_GAP: f32 = 6.0;

/// The number of lit segments for step `current` (0-based) of `total`.
pub fn lit_segments(current: usize, total: usize) -> usize {
    (current + 1).min(total)
}

/// The segment rects of a strip in `rect`: equal widths, 8 px high, centred vertically.
pub fn step_segments(rect: Rect, total: usize) -> Vec<Rect> {
    if total == 0 {
        return Vec::new();
    }
    let gaps = STEP_GAP * (total - 1) as f32;
    let w = ((rect.w - gaps) / total as f32).max(0.0);
    let y = rect.y + (rect.h - STEP_H) / 2.0;
    (0..total)
        .map(|i| Rect::new(rect.x + i as f32 * (w + STEP_GAP), y, w, STEP_H))
        .collect()
}

/// The progress strip of a multi-step flow: segments up to and including `current` are lit.
pub fn step_strip(rect: Rect, current: usize, total: usize) {
    let p = theme();
    let lit = lit_segments(current, total);
    for (i, s) in step_segments(rect, total).into_iter().enumerate() {
        let color = if i < lit { c(p.accent) } else { c(p.track) };
        draw_rounded_rectangle(s.x, s.y, s.w, s.h, STEP_H / 2.0, color);
    }
}

/// A step strip with no step reached yet: every segment unlit.
pub fn step_strip_idle(rect: Rect, total: usize) {
    for s in step_segments(rect, total) {
        draw_rounded_rectangle(s.x, s.y, s.w, s.h, STEP_H / 2.0, c(theme().track));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    fn props<'a>(help: Option<&'a str>, leading: Option<Icon>, control_w: f32) -> SettingRow<'a> {
        SettingRow {
            title: "Sensitivity",
            help,
            leading,
            control_w,
            ..Default::default()
        }
    }

    const LONG: &str = "Raise this if quiet notes are missed and lower it if the room noise starts notes by itself. \
        Calibrating the microphone sets a good value for your piano and your room, and you can always adjust it here.";

    /// A tile too narrow for its label and its tag keeps the label whole at 130 % text.
    #[test]
    fn a_tag_that_would_cut_the_label_is_left_out() {
        let tile = Rect::new(0.0, 0.0, 190.0, choice_tile_height(80.0));
        let texts = drawn_at_scale(130, || {
            paint_choice_tile(
                tile,
                Visual::default(),
                "Modern",
                Some("Default"),
                false,
                |_| {},
            );
        });
        assert!(texts.iter().any(|t| t.text == "Modern"), "{texts:?}");
        assert!(
            !texts.iter().any(|t| t.text == "Default"),
            "the tag is dropped, not the label"
        );
        let wide = Rect::new(0.0, 0.0, 300.0, tile.h);
        let texts = drawn_at_scale(130, || {
            paint_choice_tile(
                wide,
                Visual::default(),
                "Modern",
                Some("Default"),
                false,
                |_| {},
            );
        });
        assert!(
            texts.iter().any(|t| t.text == "Default"),
            "a wide tile keeps its tag"
        );
    }

    #[test]
    fn row_height_is_at_least_72_and_grows_with_long_help() {
        let plain = setting_row_height(&props(None, None, 200.0), 900.0);
        assert_eq!(plain, 72.0);
        let short = setting_row_height(&props(Some("A short hint."), None, 200.0), 900.0);
        let long = setting_row_height(&props(Some(LONG), None, 200.0), 900.0);
        assert!(short >= 72.0 && long > short, "{short} {long}");
        // A narrower row wraps the same help onto more lines.
        assert!(setting_row_height(&props(Some(LONG), None, 200.0), 500.0) > long);
        // The 48 px icon box is taller than a title alone.
        assert!(setting_row_height(&props(None, Some(Icon::Mic), 0.0), 900.0) >= 48.0 + 32.0);
    }

    #[test]
    fn extra_content_grows_the_row_and_sits_under_the_help() {
        let base = props(Some("Hint"), Some(Icon::TextSize), 200.0);
        let with = SettingRow {
            extra_h: 100.0,
            ..base
        };
        assert_eq!(
            setting_row_height(&with, 900.0) - setting_row_height(&base, 900.0),
            100.0 + EXTRA_GAP
        );
        let rect = Rect::new(100.0, 40.0, 900.0, setting_row_height(&with, 900.0));
        let extra = setting_row_extra(rect, &with);
        assert_eq!(extra.h, 100.0);
        assert_eq!(extra.bottom(), rect.bottom() - ROW_PAD_Y);
        assert_eq!(extra.x, rect.x + LEAD_BOX + LEAD_GAP);
        assert_eq!(extra.right(), rect.right() - 200.0 - ROW_GAP);
        // No extra: the row is as before.
        assert_eq!(
            setting_row_height(&base, 900.0),
            setting_row_height(
                &SettingRow {
                    extra_h: 0.0,
                    ..base
                },
                900.0
            )
        );
    }

    #[test]
    fn a_reserved_lead_keeps_the_room_of_the_icon_box() {
        let base = props(Some("Hint"), Some(Icon::Profile), 200.0);
        let reserved = SettingRow {
            lead: LeadStyle::Reserved,
            ..base
        };
        assert_eq!(
            setting_row_height(&reserved, 900.0),
            setting_row_height(&base, 900.0)
        );
        let rect = Rect::new(100.0, 40.0, 900.0, 80.0);
        let lead = setting_row_lead(rect);
        assert_eq!((lead.x, lead.w, lead.h), (rect.x, LEAD_BOX, LEAD_BOX));
        assert_eq!(lead.y + lead.h / 2.0, rect.y + rect.h / 2.0);
        for style in [LeadStyle::Accent, LeadStyle::Neutral, LeadStyle::Reserved] {
            setting_row(
                WidgetId::new("r"),
                rect,
                &SettingRow {
                    lead: style,
                    ..base
                },
            );
        }
    }

    #[test]
    fn the_card_height_fits_its_content() {
        let content_h = 200.0;
        let rect = Rect::new(10.0, 20.0, 800.0, settings_card_height(content_h));
        let body = settings_card(rect, "Card");
        assert_eq!(body.h, content_h);
        assert_eq!(body.bottom() + CARD_PAD_BOTTOM, rect.bottom());
    }

    #[test]
    fn control_rect_is_right_aligned_and_vertically_centred() {
        let p = props(Some("Hint"), Some(Icon::Speaker), 220.0);
        let rect = Rect::new(100.0, 40.0, 900.0, setting_row_height(&p, 900.0));
        let ctl = setting_row(WidgetId::new("t"), rect, &p);
        assert_eq!(ctl.right(), rect.right());
        assert_eq!(ctl.w, 220.0);
        assert_eq!(ctl.y + ctl.h / 2.0, rect.y + rect.h / 2.0);
        assert!(ctl.h >= 44.0);
    }

    #[test]
    fn card_content_starts_below_the_header_with_the_board_padding() {
        let rect = Rect::new(10.0, 20.0, 800.0, 400.0);
        let body = settings_card(rect, "APP THEME");
        assert_eq!((body.x, body.right()), (10.0 + 28.0, 800.0 + 10.0 - 28.0));
        assert_eq!(body.y, 20.0 + 20.0 + 44.0 + 4.0);
        assert_eq!(body.bottom(), rect.bottom() - 12.0);
    }

    #[test]
    fn tile_shows_the_check_badge_only_when_selected() {
        let rect = Rect::new(0.0, 0.0, 300.0, choice_tile_height(132.0));
        assert!(choice_tile_layout(rect, false).badge.is_none());
        let sel = choice_tile_layout(rect, true);
        let badge = sel.badge.expect("badge");
        assert_eq!((badge.w, badge.h), (28.0, 28.0));
        assert!(
            sel.preview.contains(badge.x + 1.0, badge.y + 1.0)
                && badge.right() <= sel.preview.right()
        );
        assert_eq!(sel.preview.h, 132.0);
    }

    #[test]
    fn tile_reports_a_click_and_paints_its_preview_once() {
        crate::ui::kit::reset();
        let rect = Rect::new(50.0, 50.0, 300.0, choice_tile_height(132.0));
        let id = WidgetId::new("tile");
        let mut clicked = false;
        let mut painted = 0;
        for input in [press(100.0, 100.0), release(100.0, 100.0)] {
            frame(input, || {
                let res = choice_tile(id, rect, "Light", Some("Default"), true, |r| {
                    painted += 1;
                    assert_eq!(r, choice_tile_layout(rect, true).preview);
                });
                clicked |= res.clicked;
            });
        }
        assert!(clicked);
        assert_eq!(painted, 2);
        // A frame without a click reports none.
        frame(at(100.0, 100.0), || {
            assert!(!choice_tile(id, rect, "Light", None, false, |_| {}).clicked);
        });
        crate::ui::kit::reset();
    }

    #[test]
    fn step_strip_lights_current_plus_one_segments() {
        assert_eq!(lit_segments(0, 4), 1);
        assert_eq!(lit_segments(2, 4), 3);
        assert_eq!(lit_segments(9, 4), 4);
        let segs = step_segments(Rect::new(10.0, 20.0, 380.0, 8.0), 4);
        assert_eq!(segs.len(), 4);
        assert!(segs.iter().all(|s| s.h == 8.0 && s.w == segs[0].w));
        assert_eq!(segs[1].x - segs[0].right(), 6.0);
        assert_eq!(segs[3].right(), 390.0);
        assert!(step_segments(Rect::new(0.0, 0.0, 100.0, 8.0), 0).is_empty());
    }

    #[test]
    fn widgets_draw_without_panic_in_every_state() {
        let rect = Rect::new(0.0, 0.0, 900.0, 120.0);
        for enabled in [true, false] {
            let p = SettingRow {
                enabled,
                first: !enabled,
                ..props(Some(LONG), Some(Icon::Plug), 100.0)
            };
            setting_row(WidgetId::new("r"), rect, &p);
        }
        step_strip(rect, 1, 4);
        step_strip_idle(rect, 4);
        paint_choice_tile(
            Rect::new(0.0, 0.0, 300.0, 240.0),
            Visual {
                focused: true,
                hover: 1.0,
                ..Visual::default()
            },
            "A very long theme name that cannot possibly fit on one line of the tile",
            Some("Default"),
            true,
            |_| {},
        );
    }
}
