//! The lesson cards' layout and painting: top bar, a centred card and the footer. Pure of
//! `Context`: it reads a [`TopBar`] and a [`CardModel`] and says what the player chose, so
//! tests can drive it headless.

use std::borrow::Cow;

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::lesson_data::{
    BetweenCard, CardModel, Cell, DrillResultCard, Fact, FactKind, Glyph, InstructionCard,
    OffersCard, PillKind, ResultCard, TopBar, Warning,
};
use crate::course::Offer;
use crate::gfx::{
    KeyCode, draw_line, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled,
    draw_styled_ellipsized, ellipsize, text_width, wrap_lines,
};
use crate::scene::course::view::paint_warning;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, ICON_PILL_H, chip, icon_pill, icon_pill_width, star_rating, tone_color,
    tone_fill,
};
use crate::ui::kit::focus;
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::progress::progress_ring_with;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const TOP_H: f32 = 104.0;
const FOOT_H: f32 = 128.0;
const PAD_X: f32 = 64.0;
const COL_W: f32 = 1120.0;
const STRIP_W: f32 = 380.0;
const STRIP_CELL_H: f32 = 8.0;
const STRIP_GAP: f32 = 6.0;
const TITLE_GAP: f32 = 32.0;
const FOOT_GAP: f32 = 14.0;
const PRIMARY_MIN_W: f32 = 220.0;
const PRIMARY_SUB_H: f32 = 72.0;
const OVERLINE_H: f32 = 20.0;
const GAP_S: f32 = 16.0;
const GAP_M: f32 = 24.0;
const GAP_L: f32 = 36.0;
const BODY_MAX_LINES: usize = 3;
const FACT_H: f32 = 96.0;
const FACT_GAP: f32 = 16.0;
const FACT_ICON_BOX: f32 = 56.0;
const FACT_PAD: f32 = 20.0;
const RING_D: f32 = 240.0;
const RING_THICK: f32 = 20.0;
const RING_GAP: f32 = 56.0;
const TILE_H: f32 = 104.0;
const TILE_GAP: f32 = 16.0;
const TILE_PAD: f32 = 20.0;
const GLYPH_BOX: f32 = 48.0;
const STAR_SIZE: f32 = 56.0;
const PILL_GAP: f32 = 12.0;
const STEP_ROW_H: f32 = 64.0;
const STEP_ROW_PAD: f32 = 24.0;
const KEYS_HINT: &str = "Esc back \u{b7} Enter continue";
const HEADLINES: [TextStyle; 3] = [TextStyle::Display, TextStyle::H1, TextStyle::H2];

fn id(name: &str) -> WidgetId {
    WidgetId::new("lesson").with(name)
}

fn offer_id(offer: Offer) -> WidgetId {
    id("offer").with(offer as u8)
}

/// What the player chose this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Back,
    Skip,
    /// Start the step: from the instruction card, or after a pass or a miss.
    Start,
    Retry,
    Next,
    Offer(Offer),
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub action: Option<Action>,
}

/// The first of `styles` in which `text` fits `max_w`, else the last.
fn fit_style(text: &str, max_w: f32, styles: &[TextStyle]) -> TextStyle {
    styles
        .iter()
        .copied()
        .find(|s| text_width(text, *s) <= max_w)
        .unwrap_or(styles[styles.len() - 1])
}

fn shown(text: &str, style: TextStyle, max_w: f32) -> Cow<'_, str> {
    ellipsize(text, style, max_w)
}

// ---------------------------------------------------------------- frame

pub struct Frame {
    pub top: Rect,
    pub foot: Rect,
    /// The centred column between the bars.
    pub col: Rect,
}

pub fn frame(content: Rect) -> Frame {
    let (top, rest) = content.split_top(TOP_H);
    let (foot, body) = rest.split_bottom(FOOT_H);
    let w = COL_W.min((content.w - 2.0 * PAD_X).max(0.0));
    let col = Rect::new(content.x + (content.w - w) / 2.0, body.y, w, body.h);
    Frame { top, foot, col }
}

// ---------------------------------------------------------------- top bar

pub struct TopLayout {
    pub back: Rect,
    /// Where the title and its sub-line are centred.
    pub title: Rect,
    pub cells: Vec<Rect>,
    pub caption: Rect,
}

fn back_props(label: &str) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind: ButtonKind::Ghost,
        size: ButtonSize::Medium,
        icon: Some(Icon::Back),
        ..ButtonProps::default()
    }
}

pub fn top_layout(content: Rect, back_label: &str, cells: usize) -> TopLayout {
    let f = frame(content);
    let h = ButtonSize::Medium.height();
    let back = Rect::new(
        f.top.x + PAD_X,
        f.top.y + (TOP_H - h) / 2.0,
        button_width(&back_props(back_label)),
        h,
    );
    let strip_x = f.top.right() - PAD_X - STRIP_W;
    let title = Rect::new(
        back.right() + TITLE_GAP,
        f.top.y,
        (strip_x - TITLE_GAP - back.right() - TITLE_GAP).max(0.0),
        TOP_H,
    );
    let stack = STRIP_CELL_H + 8.0 + TextStyle::Caption.spec().line_height;
    let y = f.top.y + (TOP_H - stack) / 2.0;
    let n = cells.max(1) as f32;
    let cell_w = ((STRIP_W - (n - 1.0) * STRIP_GAP) / n).max(2.0);
    let cells = (0..cells)
        .map(|i| {
            Rect::new(
                strip_x + i as f32 * (cell_w + STRIP_GAP),
                y,
                cell_w,
                STRIP_CELL_H,
            )
        })
        .collect();
    let caption = Rect::new(
        strip_x,
        y + STRIP_CELL_H + 8.0,
        STRIP_W,
        TextStyle::Caption.spec().line_height,
    );
    TopLayout {
        back,
        title,
        cells,
        caption,
    }
}

fn draw_top(top: &TopBar, content: Rect, out: &mut Outcome) {
    let p = theme();
    let l = top_layout(content, top.leave.label(), top.cells.len());
    let f = frame(content);
    draw_line(
        f.top.x,
        f.top.bottom() - 0.5,
        f.top.right(),
        f.top.bottom() - 0.5,
        1.0,
        c(p.border),
    );
    if button(id("back-top"), l.back, &back_props(top.leave.label())).clicked {
        out.action = Some(Action::Back);
    }
    let stack = TextStyle::H3.spec().line_height + TextStyle::Caption.spec().line_height;
    let y = l.title.y + (TOP_H - stack) / 2.0;
    let name = shown(&top.title, TextStyle::H3, l.title.w);
    let w = text_width(&name, TextStyle::H3);
    draw_styled(
        &name,
        l.title.x + (l.title.w - w) / 2.0,
        y,
        TextStyle::H3,
        c(p.text),
    );
    let sub = shown(&top.sub, TextStyle::Caption, l.title.w);
    let w = text_width(&sub, TextStyle::Caption);
    draw_styled(
        &sub,
        l.title.x + (l.title.w - w) / 2.0,
        y + TextStyle::H3.spec().line_height,
        TextStyle::Caption,
        c(p.text_muted),
    );
    for (cell, r) in top.cells.iter().zip(&l.cells) {
        let col = match cell {
            Cell::Done => c(p.success),
            Cell::Current => c(p.accent),
            Cell::Rest => c(p.track),
        };
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, r.h / 2.0, col);
    }
    let w = text_width(&top.caption, TextStyle::Caption);
    draw_styled(
        &top.caption,
        l.caption.right() - w,
        l.caption.y,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

// ---------------------------------------------------------------- footer

#[derive(Clone, Debug, PartialEq)]
pub struct FootItem {
    pub action: Action,
    pub label: String,
    pub kind: ButtonKind,
    pub icon: Option<Icon>,
    pub sub: Option<String>,
}

impl FootItem {
    fn plain(action: Action, label: &str, kind: ButtonKind) -> Self {
        Self {
            action,
            label: label.to_string(),
            kind,
            icon: None,
            sub: None,
        }
    }

    fn props(&self) -> ButtonProps<'_> {
        ButtonProps {
            label: &self.label,
            kind: self.kind,
            size: ButtonSize::Large,
            icon: self.icon,
            sub_label: self.sub.as_deref(),
            ..ButtonProps::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FootSpec {
    pub left: Vec<FootItem>,
    pub primary: Option<FootItem>,
    pub caption: String,
}

pub fn foot_spec(card: &CardModel, back_label: &str) -> FootSpec {
    use ButtonKind::{Link, Primary, Secondary};
    let back = |label: &str| FootItem::plain(Action::Back, label, Secondary);
    let retry = FootItem {
        icon: Some(Icon::Retry),
        ..FootItem::plain(Action::Retry, "Retry", Secondary)
    };
    let caption = KEYS_HINT.to_string();
    match card {
        CardModel::Instruction(c) => {
            let mut left = vec![back("Back")];
            if c.can_skip {
                left.push(FootItem::plain(Action::Skip, "Skip this lesson", Link));
            }
            let start = FootItem {
                icon: Some(Icon::Play),
                ..FootItem::plain(Action::Start, c.start_label, Primary)
            };
            FootSpec {
                left,
                primary: Some(start),
                caption,
            }
        }
        CardModel::Between(c) => FootSpec {
            left: vec![back("Back")],
            primary: Some(FootItem::plain(Action::Start, c.primary, Primary)),
            caption,
        },
        CardModel::Offers(c) => FootSpec {
            left: vec![back("Back")],
            primary: None,
            caption: c.hint.to_string(),
        },
        CardModel::Result(c) => match &c.next {
            Some(next) => FootSpec {
                left: vec![back(back_label), retry],
                primary: Some(FootItem {
                    sub: Some(next.clone()),
                    ..FootItem::plain(Action::Next, "Next lesson", Primary)
                }),
                caption,
            },
            None => FootSpec {
                left: vec![retry],
                primary: Some(FootItem::plain(Action::Back, back_label, Primary)),
                caption,
            },
        },
        CardModel::Drill(_) => FootSpec {
            left: vec![retry],
            primary: Some(FootItem::plain(Action::Back, back_label, Primary)),
            caption,
        },
    }
}

pub struct FootLayout {
    pub left: Vec<Rect>,
    pub primary: Option<Rect>,
    pub caption: Rect,
}

pub fn foot_layout(content: Rect, spec: &FootSpec) -> FootLayout {
    let f = frame(content);
    let mid = f.foot.y + FOOT_H / 2.0;
    let mut x = f.foot.x + PAD_X;
    let left = spec
        .left
        .iter()
        .map(|item| {
            let h = ButtonSize::Large.height();
            let r = Rect::new(x, mid - h / 2.0, button_width(&item.props()), h);
            x = r.right() + FOOT_GAP;
            r
        })
        .collect();
    let primary = spec.primary.as_ref().map(|item| {
        let h = if item.sub.is_some() {
            PRIMARY_SUB_H
        } else {
            ButtonSize::Large.height()
        };
        let w = button_width(&item.props()).max(PRIMARY_MIN_W);
        Rect::new(f.foot.right() - PAD_X - w, mid - h / 2.0, w, h)
    });
    let right = primary.map_or(f.foot.right() - PAD_X, |r| r.x - GAP_M);
    let w = text_width(&spec.caption, TextStyle::Caption);
    let caption = Rect::new(
        right - w,
        mid - TextStyle::Caption.spec().line_height / 2.0,
        w,
        TextStyle::Caption.spec().line_height,
    );
    FootLayout {
        left,
        primary,
        caption,
    }
}

fn draw_foot(spec: &FootSpec, content: Rect, out: &mut Outcome) {
    let p = theme();
    let f = frame(content);
    draw_line(
        f.foot.x,
        f.foot.y + 0.5,
        f.foot.right(),
        f.foot.y + 0.5,
        1.0,
        c(p.border),
    );
    let l = foot_layout(content, spec);
    for (i, (item, r)) in spec.left.iter().zip(&l.left).enumerate() {
        if button(id("foot").with(i), *r, &item.props()).clicked {
            out.action = Some(item.action);
        }
    }
    if let (Some(item), Some(r)) = (&spec.primary, l.primary)
        && button(id("primary"), r, &item.props()).clicked
    {
        out.action = Some(item.action);
    }
    draw_styled(
        &spec.caption,
        l.caption.x,
        l.caption.y,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

// ---------------------------------------------------------------- shared pieces

fn overline(text: &str, x: f32, y: f32, max_w: f32) {
    draw_styled_ellipsized(
        &text.to_uppercase(),
        x,
        y,
        max_w,
        TextStyle::Overline,
        c(theme().accent_text),
    );
}

fn headline(text: &str, x: f32, y: f32, max_w: f32) -> f32 {
    let style = fit_style(text, max_w, &HEADLINES);
    draw_styled_ellipsized(text, x, y, max_w, style, c(theme().text));
    style.spec().line_height
}

fn headline_h(text: &str, max_w: f32) -> f32 {
    fit_style(text, max_w, &HEADLINES).spec().line_height
}

/// `y0` that centres a block of height `h` in `col`, never above its top.
fn centre(col: Rect, h: f32) -> f32 {
    col.y + ((col.h - h) / 2.0).max(0.0)
}

// ---------------------------------------------------------------- instruction

pub struct InstructionPlan {
    pub overline: Rect,
    pub headline: Rect,
    pub body: Rect,
    pub body_lines: Vec<String>,
    pub warning: Option<(Rect, Vec<String>)>,
    pub facts: Vec<Rect>,
    pub next: Rect,
    pub next_lines: Vec<String>,
    pub bottom: f32,
}

fn warning_lines(w: &Warning, width: f32) -> Vec<String> {
    wrap_lines(
        w.body,
        TextStyle::Small,
        (width - 2.0 * 16.0 - 24.0 - 12.0).max(0.0),
        None,
    )
}

pub fn plan_instruction(col: Rect, card: &InstructionCard, y0: f32) -> InstructionPlan {
    let mut y = y0;
    let overline = Rect::new(col.x, y, col.w, OVERLINE_H);
    y += OVERLINE_H + GAP_S;
    let hh = headline_h(&card.headline, col.w);
    let headline = Rect::new(col.x, y, col.w, hh);
    y += hh + GAP_S;
    let body_lines = wrap_lines(&card.body, TextStyle::Body, col.w, Some(BODY_MAX_LINES));
    let bh = body_lines.len() as f32 * TextStyle::Body.spec().line_height;
    let body = Rect::new(col.x, y, col.w, bh);
    y += bh + GAP_L;
    let warning = card.warning.as_ref().map(|w| {
        let lines = warning_lines(w, col.w);
        let h = 2.0 * 16.0
            + TextStyle::BodyStrong.spec().line_height
            + lines.len() as f32 * TextStyle::Small.spec().line_height;
        let r = Rect::new(col.x, y, col.w, h);
        y += h + GAP_M;
        (r, lines)
    });
    let n = card.facts.len().max(1);
    let fw = (col.w - (n as f32 - 1.0) * FACT_GAP) / n as f32;
    let facts = (0..card.facts.len())
        .map(|i| Rect::new(col.x + i as f32 * (fw + FACT_GAP), y, fw, FACT_H))
        .collect();
    y += FACT_H + GAP_M;
    let next_lines = wrap_lines(&card.next_line, TextStyle::Small, col.w, Some(2));
    let nh = next_lines.len() as f32 * TextStyle::Small.spec().line_height;
    let next = Rect::new(col.x, y, col.w, nh);
    InstructionPlan {
        overline,
        headline,
        body,
        body_lines,
        warning,
        facts,
        next,
        next_lines,
        bottom: y + nh,
    }
}

fn fact_icon(kind: FactKind) -> Icon {
    match kind {
        FactKind::Hand => Icon::Keys,
        FactKind::Speed => Icon::Clock,
        FactKind::Goal => Icon::Check,
    }
}

fn draw_fact(r: Rect, fact: &Fact) {
    let p = theme();
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(p.surface));
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD, 1.0, c(p.border));
    let box_r = Rect::new(
        r.x + FACT_PAD,
        r.y + (r.h - FACT_ICON_BOX) / 2.0,
        FACT_ICON_BOX,
        FACT_ICON_BOX,
    );
    draw_rounded_rectangle(
        box_r.x,
        box_r.y,
        box_r.w,
        box_r.h,
        radius::CONTROL,
        c(p.accent_soft),
    );
    draw_icon(
        fact_icon(fact.kind),
        box_r.x + box_r.w / 2.0,
        box_r.y + box_r.h / 2.0,
        28.0,
        c(p.accent_text),
    );
    let x = box_r.right() + FACT_PAD;
    let w = (r.right() - FACT_PAD - x).max(0.0);
    let stack = TextStyle::Caption.spec().line_height + TextStyle::BodyStrong.spec().line_height;
    let y = r.y + (r.h - stack) / 2.0;
    draw_styled_ellipsized(fact.label, x, y, w, TextStyle::Caption, c(p.text_muted));
    draw_styled_ellipsized(
        &fact.value,
        x,
        y + TextStyle::Caption.spec().line_height,
        w,
        TextStyle::BodyStrong,
        c(p.text),
    );
}

fn draw_instruction(col: Rect, card: &InstructionCard) {
    let p = theme();
    let y0 = centre(col, plan_instruction(col, card, 0.0).bottom);
    let plan = plan_instruction(col, card, y0);
    overline(
        &card.overline,
        plan.overline.x,
        plan.overline.y,
        plan.overline.w,
    );
    headline(
        &card.headline,
        plan.headline.x,
        plan.headline.y,
        plan.headline.w,
    );
    for (i, line) in plan.body_lines.iter().enumerate() {
        draw_styled(
            line,
            plan.body.x,
            plan.body.y + i as f32 * TextStyle::Body.spec().line_height,
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    if let Some((r, lines)) = &plan.warning {
        paint_warning(*r, lines);
    }
    for (r, fact) in plan.facts.iter().zip(&card.facts) {
        draw_fact(*r, fact);
    }
    for (i, line) in plan.next_lines.iter().enumerate() {
        draw_styled(
            line,
            plan.next.x,
            plan.next.y + i as f32 * TextStyle::Small.spec().line_height,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
}

// ---------------------------------------------------------------- between

pub struct BetweenPlan {
    pub overline: Rect,
    pub ring: Rect,
    pub text: Rect,
    pub bottom: f32,
}

pub fn plan_between(col: Rect, y0: f32) -> BetweenPlan {
    let overline = Rect::new(col.x, y0, col.w, OVERLINE_H);
    let y = y0 + OVERLINE_H + GAP_L;
    let ring = Rect::new(col.x, y, RING_D, RING_D);
    let tx = ring.right() + RING_GAP;
    let text = Rect::new(tx, y, (col.right() - tx).max(0.0), RING_D);
    BetweenPlan {
        overline,
        ring,
        text,
        bottom: ring.bottom(),
    }
}

fn draw_between(col: Rect, card: &BetweenCard) {
    let p = theme();
    let y0 = centre(col, plan_between(col, 0.0).bottom);
    let plan = plan_between(col, y0);
    overline(
        card.overline,
        plan.overline.x,
        plan.overline.y,
        plan.overline.w,
    );
    let tone = if card.passed {
        ChipTone::Success
    } else {
        ChipTone::Accent
    };
    let r = plan.ring;
    progress_ring_with(
        r.x + r.w / 2.0,
        r.y + r.h / 2.0,
        r.w,
        card.percent as f32 / 100.0,
        tone,
        RING_THICK,
        &format!("{}%", card.percent),
        None,
    );
    let t = plan.text;
    let hh = headline_h(&card.headline, t.w);
    let sub_lines = wrap_lines(&card.sub, TextStyle::Body, t.w, Some(2));
    let sub_h = sub_lines.len() as f32 * TextStyle::Body.spec().line_height;
    let cap_h = card
        .caption
        .as_ref()
        .map_or(0.0, |_| 8.0 + TextStyle::Caption.spec().line_height);
    let total = hh + 12.0 + sub_h + cap_h;
    let mut y = t.y + (t.h - total) / 2.0;
    headline(&card.headline, t.x, y, t.w);
    y += hh + 12.0;
    for (i, line) in sub_lines.iter().enumerate() {
        draw_styled(
            line,
            t.x,
            y + i as f32 * TextStyle::Body.spec().line_height,
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    if let Some(cap) = &card.caption {
        draw_styled_ellipsized(
            cap,
            t.x,
            y + sub_h + 8.0,
            t.w,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
}

// ---------------------------------------------------------------- offers

pub struct OffersPlan {
    pub overline: Rect,
    pub headline: Rect,
    pub tiles: Vec<Rect>,
    pub bottom: f32,
}

pub fn plan_offers(col: Rect, card: &OffersCard, y0: f32) -> OffersPlan {
    let overline = Rect::new(col.x, y0, col.w, OVERLINE_H);
    let mut y = y0 + OVERLINE_H + GAP_S;
    let hh = headline_h(card.headline, col.w);
    let headline = Rect::new(col.x, y, col.w, hh);
    y += hh + GAP_L;
    let tw = (col.w - TILE_GAP) / 2.0;
    let tiles: Vec<Rect> = (0..card.tiles.len())
        .map(|i| {
            Rect::new(
                col.x + (i % 2) as f32 * (tw + TILE_GAP),
                y + (i / 2) as f32 * (TILE_H + TILE_GAP),
                tw,
                TILE_H,
            )
        })
        .collect();
    let rows = card.tiles.len().div_ceil(2) as f32;
    let bottom = y + rows * TILE_H + (rows - 1.0).max(0.0) * TILE_GAP;
    OffersPlan {
        overline,
        headline,
        tiles,
        bottom,
    }
}

/// The tiles as drawn: the block centred in the column.
pub fn offers_at(col: Rect, card: &OffersCard) -> OffersPlan {
    plan_offers(col, card, centre(col, plan_offers(col, card, 0.0).bottom))
}

fn draw_glyph(g: Glyph, r: Rect) {
    let p = theme();
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, c(p.surface_raised));
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let text = match g {
        Glyph::SlowDown => "\u{2212}10",
        Glyph::OneHand => "R",
        Glyph::LearnMode | Glyph::Again => {
            let icon = if g == Glyph::LearnMode {
                Icon::Pause
            } else {
                Icon::Retry
            };
            draw_icon(icon, cx, cy, 26.0, c(p.accent_text));
            return;
        }
    };
    let w = text_width(text, TextStyle::BodyStrong);
    draw_styled(
        text,
        cx - w / 2.0,
        cy - TextStyle::BodyStrong.spec().line_height / 2.0,
        TextStyle::BodyStrong,
        c(p.accent_text),
    );
}

fn draw_offers(col: Rect, card: &OffersCard, entered: bool, out: &mut Outcome) {
    let p = theme();
    let plan = offers_at(col, card);
    overline(
        card.overline,
        plan.overline.x,
        plan.overline.y,
        plan.overline.w,
    );
    headline(
        card.headline,
        plan.headline.x,
        plan.headline.y,
        plan.headline.w,
    );
    if entered
        && let Some(keep) = card
            .tiles
            .iter()
            .find(|t| t.offer == Offer::KeepTrying)
            .or(card.tiles.first())
    {
        focus::focus(offer_id(keep.offer));
    }
    for (tile, r) in card.tiles.iter().zip(&plan.tiles) {
        let res = interact(offer_id(tile.offer), *r, true, true);
        let fill = if res.focused {
            c(p.accent_soft)
        } else if res.hovered {
            c(p.surface_hover)
        } else {
            c(p.surface)
        };
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, fill);
        let (edge, w) = if res.focused {
            (c(p.accent), 2.0)
        } else {
            (c(p.border), 1.0)
        };
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD, w, edge);
        let g = Rect::new(
            r.x + TILE_PAD,
            r.y + (r.h - GLYPH_BOX) / 2.0,
            GLYPH_BOX,
            GLYPH_BOX,
        );
        draw_glyph(tile.glyph, g);
        let x = g.right() + TILE_PAD;
        let w = (r.right() - TILE_PAD - x).max(0.0);
        let stack =
            TextStyle::BodyStrong.spec().line_height + TextStyle::Caption.spec().line_height;
        let y = r.y + (r.h - stack) / 2.0;
        draw_styled_ellipsized(tile.title, x, y, w, TextStyle::BodyStrong, c(p.text));
        draw_styled_ellipsized(
            &tile.desc,
            x,
            y + TextStyle::BodyStrong.spec().line_height,
            w,
            TextStyle::Caption,
            c(p.text_muted),
        );
        if res.visual.focused {
            paint_focus_ring(*r, radius::CARD, c(p.bg));
        }
        if res.clicked {
            out.action = Some(Action::Offer(tile.offer));
        }
    }
}

// ---------------------------------------------------------------- result

pub struct ResultPlan {
    pub overline: Rect,
    pub chip: Option<Rect>,
    pub stars: Rect,
    pub star_caption: Rect,
    pub percent: Rect,
    pub sub: Option<Rect>,
    pub pills: Vec<Rect>,
    pub bottom: f32,
}

pub fn plan_result(col: Rect, card: &ResultCard, y0: f32) -> ResultPlan {
    let overline = Rect::new(col.x, y0, col.w, OVERLINE_H);
    let chip_r = card.chip.as_ref().map(|label| {
        let w = crate::ui::kit::display::chip_width(label, false);
        Rect::new(col.right() - w, y0 - (CHIP_H - OVERLINE_H) / 2.0, w, CHIP_H)
    });
    let y = y0 + OVERLINE_H + GAP_L;
    let stars_w = 3.0 * STAR_SIZE + 2.0 * space::S4;
    let stars = Rect::new(col.x, y, stars_w, STAR_SIZE);
    let cap_h = TextStyle::Caption.spec().line_height;
    let star_caption = Rect::new(col.x, stars.bottom() + 6.0, stars_w, cap_h);
    let px = stars.right() + RING_GAP;
    let ph = TextStyle::Display.spec().line_height;
    let percent = Rect::new(px, y - 8.0, (col.right() - px).max(0.0), ph);
    let sub = card.percent_sub.as_ref().map(|_| {
        Rect::new(
            px,
            percent.bottom(),
            percent.w,
            TextStyle::Small.spec().line_height,
        )
    });
    let row_bottom = star_caption
        .bottom()
        .max(sub.map_or(percent.bottom(), |s| s.bottom()));
    let mut x = col.x;
    let py = row_bottom + GAP_L;
    let pills: Vec<Rect> = card
        .pills
        .iter()
        .map(|pill| {
            let w = icon_pill_width(&pill.label, pill.kind == PillKind::Flame);
            let r = Rect::new(x, py, w, ICON_PILL_H);
            x += w + PILL_GAP;
            r
        })
        .collect();
    let bottom = if pills.is_empty() {
        row_bottom
    } else {
        py + ICON_PILL_H
    };
    ResultPlan {
        overline,
        chip: chip_r,
        stars,
        star_caption,
        percent,
        sub,
        pills,
        bottom,
    }
}

fn draw_result(col: Rect, card: &ResultCard) {
    let p = theme();
    let y0 = centre(col, plan_result(col, card, 0.0).bottom);
    let plan = plan_result(col, card, y0);
    let chip_w = plan.chip.map_or(0.0, |r| r.w + GAP_M);
    overline(
        card.overline,
        plan.overline.x,
        plan.overline.y,
        plan.overline.w - chip_w,
    );
    if let (Some(r), Some(label)) = (plan.chip, &card.chip) {
        chip((r.x, r.y), label, ChipTone::Success, false);
    }
    star_rating(plan.stars.x, plan.stars.y, STAR_SIZE, card.stars, 3);
    draw_styled_ellipsized(
        &card.star_caption,
        plan.star_caption.x,
        plan.star_caption.y,
        plan.star_caption.w,
        TextStyle::Caption,
        c(p.text_muted),
    );
    draw_styled_ellipsized(
        &card.percent,
        plan.percent.x,
        plan.percent.y,
        plan.percent.w,
        TextStyle::Display,
        c(p.text),
    );
    if let (Some(r), Some(text)) = (plan.sub, &card.percent_sub) {
        draw_styled_ellipsized(text, r.x, r.y, r.w, TextStyle::Small, c(p.text_muted));
    }
    for (pill, r) in card.pills.iter().zip(&plan.pills) {
        let (icon, text) = match pill.kind {
            PillKind::Plain => (None, c(p.text)),
            PillKind::Flame => (Some((Icon::Flame, tone_color(ChipTone::Accent))), c(p.text)),
            PillKind::Muted => (None, c(p.text_muted)),
        };
        icon_pill(
            None,
            (r.x, r.y),
            &pill.label,
            icon,
            tone_fill(ChipTone::Neutral),
            text,
        );
    }
}

// ---------------------------------------------------------------- drill result

pub struct DrillPlan {
    pub percent: Rect,
    pub text: Rect,
    pub row: Rect,
    pub bottom: f32,
}

pub fn plan_drill(col: Rect, y0: f32) -> DrillPlan {
    let ph = TextStyle::Display.spec().line_height;
    let w = TextStyle::Display.spec().size * 2.6;
    let percent = Rect::new(col.x, y0, w, ph);
    let tx = percent.right() + GAP_L;
    let text = Rect::new(tx, y0, (col.right() - tx).max(0.0), ph);
    let row = Rect::new(col.x, y0 + ph + GAP_L, col.w, STEP_ROW_H);
    DrillPlan {
        percent,
        text,
        row,
        bottom: row.bottom(),
    }
}

fn draw_drill(col: Rect, card: &DrillResultCard) {
    let p = theme();
    let y0 = centre(col, plan_drill(col, 0.0).bottom);
    let plan = plan_drill(col, y0);
    draw_styled_ellipsized(
        &card.percent,
        plan.percent.x,
        plan.percent.y,
        plan.percent.w,
        TextStyle::Display,
        c(p.text),
    );
    let stack = TextStyle::H3.spec().line_height + TextStyle::Body.spec().line_height;
    let y = plan.text.y + (plan.text.h - stack) / 2.0;
    draw_styled_ellipsized(
        &card.bars,
        plan.text.x,
        y,
        plan.text.w,
        TextStyle::H3,
        c(p.text),
    );
    draw_styled_ellipsized(
        card.sub,
        plan.text.x,
        y + TextStyle::H3.spec().line_height,
        plan.text.w,
        TextStyle::Body,
        c(p.text_muted),
    );
    let r = plan.row;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(p.surface));
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD, 1.0, c(p.border));
    let ty = r.y + (r.h - TextStyle::BodyStrong.spec().line_height) / 2.0;
    draw_styled(
        "Steps done",
        r.x + STEP_ROW_PAD,
        r.y + (r.h - TextStyle::Caption.spec().line_height) / 2.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
    let w = text_width(&card.steps_done, TextStyle::BodyStrong).min(r.w / 2.0);
    draw_styled_ellipsized(
        &card.steps_done,
        r.right() - STEP_ROW_PAD - w,
        ty,
        w,
        TextStyle::BodyStrong,
        c(p.text),
    );
}

// ---------------------------------------------------------------- draw

/// The action the Enter key stands for on a card: its primary button.
fn enter_action(card: &CardModel) -> Action {
    match card {
        CardModel::Instruction(_) | CardModel::Between(_) => Action::Start,
        CardModel::Offers(c) => Action::Offer(
            c.tiles
                .iter()
                .find(|t| t.offer == Offer::KeepTrying)
                .or(c.tiles.first())
                .map_or(Offer::KeepTrying, |t| t.offer),
        ),
        CardModel::Result(c) => {
            if c.next.is_some() {
                Action::Next
            } else {
                Action::Back
            }
        }
        CardModel::Drill(_) => Action::Back,
    }
}

/// Draw the screen inside `content` and say what the player chose. `entered` is true on the
/// first frame of a card, so a card can set its default focus.
pub fn draw(top: &TopBar, card: &CardModel, entered: bool, content: Rect) -> Outcome {
    let mut out = Outcome::default();
    let f = frame(content);
    draw_top(top, content, &mut out);
    match card {
        CardModel::Instruction(c) => draw_instruction(f.col, c),
        CardModel::Between(c) => draw_between(f.col, c),
        CardModel::Offers(c) => draw_offers(f.col, c, entered, &mut out),
        CardModel::Result(c) => draw_result(f.col, c),
        CardModel::Drill(c) => draw_drill(f.col, c),
    }
    draw_foot(&foot_spec(card, top.leave.label()), content, &mut out);
    // The keys come last: a focused widget takes Enter before the card does.
    if focus::consume_unclaimed(KeyCode::Enter) && out.action.is_none() {
        out.action = Some(enter_action(card));
    }
    if focus::consume_unclaimed(KeyCode::Escape) && out.action.is_none() {
        out.action = Some(Action::Back);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::model::{NoteSource, Unit};
    use crate::course::{Course, Hands, Lesson, Rung};
    use crate::scene::courses::lesson_data::{
        DrillText, Finished, Identity, Leave, NextLesson, Steps, between_miss, between_pass,
        drill_result_card, instruction_card, offers_card, result_card, top_bar,
    };
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame as kit_frame, keys, press, release};
    use neothesia_core::design::studio::{ThemeKind, size};

    const LONG: &str =
        "A very long title that goes on and on about nothing in particular, really!!!!";

    fn lesson(id: &str, title: &str, hands: Hands, tags: &[&str]) -> Lesson {
        Lesson {
            id: id.into(),
            title: title.into(),
            instruction: "Press the key just left of the two black keys.".into(),
            source: NoteSource::Melody {
                right: "C4/4".into(),
                left: Some("C3/4".into()),
            },
            hands,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            bpm: 72.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    fn course(title: &str) -> Course {
        Course {
            id: "piano".into(),
            title: title.into(),
            description: String::new(),
            units: vec![Unit {
                id: "u1".into(),
                title: "First notes".into(),
                lessons: vec![
                    lesson("find-c", "Find middle C", Hands::Right, &[]),
                    lesson("hot-cross", "Hot cross buns", Hands::Both, &["chord"]),
                ],
            }],
        }
    }

    fn rung(speed: f32, learn: bool) -> Rung {
        Rung {
            hand: Hands::Right,
            learn_mode: learn,
            speed,
        }
    }

    fn ident(lesson_id: &str, leave: Leave, mic: bool) -> Identity {
        Identity::new(&course("Piano from zero"), lesson_id, leave, None, mic)
    }

    fn top(i: &Identity) -> TopBar {
        top_bar(
            i,
            Steps {
                passed: 1,
                total: 4,
            },
        )
    }

    fn finished(stars: u8, next: bool) -> Finished {
        Finished {
            stars,
            accuracy: 0.91,
            previous_best: Some(0.8),
            unit_completed: None,
            course_completed: false,
            xp: 40,
            streak: 3,
            session: None,
            next: next.then(|| NextLesson {
                unit_number: 1,
                title: "Hot cross buns".into(),
            }),
        }
    }

    fn drill() -> (Identity, CardModel) {
        let d = DrillText {
            song: "F\u{fc}r Elise".into(),
            first_bar: 9,
            last_bar: 12,
        };
        let i = Identity::new(
            &course("Piano from zero"),
            "find-c",
            Leave::Song,
            Some(d.clone()),
            false,
        );
        (
            i,
            CardModel::Drill(drill_result_card(&d, 0.86, &[0.6, 0.7, 0.8, 0.9, 1.0])),
        )
    }

    /// One card per phase, with the lesson it belongs to.
    fn cards() -> Vec<(&'static str, Identity, CardModel)> {
        let i = ident("find-c", Leave::Course, false);
        let steps = Steps {
            passed: 1,
            total: 4,
        };
        let (di, dc) = drill();
        vec![
            (
                "instruction",
                i.clone(),
                CardModel::Instruction(instruction_card(
                    &i,
                    rung(0.7, false),
                    Some(rung(0.85, false)),
                    steps,
                )),
            ),
            (
                "pass",
                i.clone(),
                CardModel::Between(between_pass(0.92, false, 2, Some(rung(0.85, false)))),
            ),
            (
                "miss",
                i.clone(),
                CardModel::Between(between_miss(0.64, 0.8, rung(0.7, false), 1)),
            ),
            (
                "offers",
                i.clone(),
                CardModel::Offers(offers_card(
                    rung(0.7, false),
                    &[
                        Offer::SlowDown,
                        Offer::OneHand,
                        Offer::LearnMode,
                        Offer::KeepTrying,
                    ],
                )),
            ),
            (
                "result",
                i.clone(),
                CardModel::Result(result_card(&i, &finished(2, true))),
            ),
            (
                "result-last",
                i.clone(),
                CardModel::Result(result_card(&i, &finished(1, false))),
            ),
            ("drill", di, dc),
        ]
    }

    fn content(window: f32) -> Rect {
        Rect::new(0.0, 0.0, window, crate::gfx::VIRTUAL_H)
    }

    fn run(top: &TopBar, card: &CardModel, entered: bool, input: FrameInput) -> Outcome {
        let mut out = Outcome::default();
        kit_frame(input, || out = draw(top, card, entered, content(1920.0)));
        out
    }

    /// Frame 1 enters the card, frame 2 carries `input`.
    fn press_on(top: &TopBar, card: &CardModel, input: FrameInput) -> Outcome {
        crate::ui::kit::reset();
        run(top, card, true, FrameInput::default());
        let out = run(top, card, false, input);
        crate::ui::kit::reset();
        out
    }

    fn click(top: &TopBar, card: &CardModel, r: Rect) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        run(top, card, true, FrameInput::default());
        run(top, card, false, press(x, y));
        let out = run(top, card, false, release(x, y));
        crate::ui::kit::reset();
        out
    }

    #[test]
    fn enter_is_the_primary_action_of_every_phase() {
        for (name, i, card) in cards() {
            let want = match name {
                "instruction" | "pass" | "miss" => Action::Start,
                "offers" => Action::Offer(Offer::KeepTrying),
                "result" => Action::Next,
                _ => Action::Back,
            };
            let out = press_on(&top(&i), &card, keys(&[KeyCode::Enter]));
            assert_eq!(out.action, Some(want), "{name}");
        }
    }

    #[test]
    fn escape_is_back_on_every_card() {
        for (name, i, card) in cards() {
            assert_eq!(
                press_on(&top(&i), &card, keys(&[KeyCode::Escape])).action,
                Some(Action::Back),
                "{name}"
            );
        }
    }

    #[test]
    fn nothing_happens_without_input() {
        for (name, i, card) in cards() {
            assert_eq!(
                press_on(&top(&i), &card, FrameInput::default()).action,
                None,
                "{name}"
            );
        }
    }

    #[test]
    fn the_back_button_names_where_it_goes() {
        for (leave, label) in [
            (Leave::Course, "Back to course"),
            (Leave::Learn, "Back to Learn"),
            (Leave::Song, "Back to song"),
        ] {
            let i = ident("find-c", leave, false);
            assert_eq!(top(&i).leave.label(), label);
            let card = &cards()[0].2;
            let l = top_layout(content(1920.0), label, 4);
            assert_eq!(click(&top(&i), card, l.back).action, Some(Action::Back));
        }
    }

    #[test]
    fn the_footer_buttons_do_what_they_say() {
        let all = cards();
        let (i, card) = (&all[0].1, &all[0].2);
        let spec = foot_spec(card, "Back to course");
        let l = foot_layout(content(1920.0), &spec);
        assert_eq!(click(&top(i), card, l.left[0]).action, Some(Action::Back));
        assert_eq!(click(&top(i), card, l.left[1]).action, Some(Action::Skip));
        assert_eq!(
            click(&top(i), card, l.primary.unwrap()).action,
            Some(Action::Start)
        );

        let (i, card) = (&all[4].1, &all[4].2);
        let l = foot_layout(content(1920.0), &foot_spec(card, "Back to course"));
        assert_eq!(click(&top(i), card, l.left[0]).action, Some(Action::Back));
        assert_eq!(click(&top(i), card, l.left[1]).action, Some(Action::Retry));
        assert_eq!(
            click(&top(i), card, l.primary.unwrap()).action,
            Some(Action::Next)
        );
    }

    #[test]
    fn skip_is_for_lessons_only_and_plays_anyway_for_a_chord_lesson_on_a_mic() {
        let all = cards();
        let drill_spec = foot_spec(&all[6].2, "Back to song");
        assert!(drill_spec.left.iter().all(|b| b.action != Action::Skip));
        assert_eq!(
            drill_spec.primary.as_ref().map(|b| b.label.as_str()),
            Some("Back to song")
        );
        assert_eq!(
            foot_spec(&all[0].2, "x")
                .left
                .iter()
                .filter(|b| b.action == Action::Skip)
                .count(),
            1
        );

        let i = ident("hot-cross", Leave::Course, true);
        let card = CardModel::Instruction(instruction_card(
            &i,
            rung(0.7, false),
            None,
            Steps {
                passed: 0,
                total: 3,
            },
        ));
        let spec = foot_spec(&card, "x");
        assert_eq!(
            spec.primary.as_ref().map(|b| b.label.as_str()),
            Some("Play anyway")
        );
        let CardModel::Instruction(c) = &card else {
            unreachable!()
        };
        assert!(c.warning.is_some());
        assert!(
            plan_instruction(frame(content(1920.0)).col, c, 0.0)
                .warning
                .is_some()
        );
    }

    #[test]
    fn the_result_without_a_next_lesson_ends_on_the_back_button() {
        let all = cards();
        let spec = foot_spec(&all[5].2, "Back to Learn");
        assert_eq!(
            spec.primary.as_ref().map(|b| (b.action, b.label.as_str())),
            Some((Action::Back, "Back to Learn"))
        );
        assert_eq!(spec.left.len(), 1);
        let with = foot_spec(&all[4].2, "Back to course");
        assert_eq!(
            with.primary.as_ref().and_then(|b| b.sub.as_deref()),
            Some("Unit 1 \u{b7} Hot cross buns")
        );
    }

    fn offer_tiles() -> (TopBar, CardModel, OffersPlan) {
        let all = cards();
        let CardModel::Offers(o) = &all[3].2 else {
            unreachable!()
        };
        let plan = offers_at(frame(content(1920.0)).col, o);
        (top(&all[3].1), all[3].2.clone(), plan)
    }

    #[test]
    fn keep_trying_starts_focused_and_the_arrows_move_across_the_two_by_two_grid() {
        let (top, card, plan) = offer_tiles();
        let CardModel::Offers(o) = &card else {
            unreachable!()
        };
        let at = |offer: Offer| o.tiles.iter().position(|t| t.offer == offer).unwrap();
        let (keep, learn, one) = (
            at(Offer::KeepTrying),
            at(Offer::LearnMode),
            at(Offer::OneHand),
        );
        assert_eq!((plan.tiles.len(), keep), (4, 3));

        crate::ui::kit::reset();
        run(&top, &card, true, FrameInput::default());
        assert_eq!(focus::focused(), Some(offer_id(Offer::KeepTrying)));
        run(&top, &card, false, keys(&[KeyCode::Left]));
        run(&top, &card, false, FrameInput::default());
        assert_eq!(focus::focused(), Some(offer_id(o.tiles[learn].offer)));
        run(&top, &card, false, keys(&[KeyCode::Up]));
        run(&top, &card, false, FrameInput::default());
        assert_eq!(focus::focused(), Some(offer_id(Offer::SlowDown)));
        run(&top, &card, false, keys(&[KeyCode::Right]));
        run(&top, &card, false, FrameInput::default());
        assert_eq!(focus::focused(), Some(offer_id(o.tiles[one].offer)));
        let out = run(&top, &card, false, keys(&[KeyCode::Enter]));
        assert_eq!(out.action, Some(Action::Offer(Offer::OneHand)));
        crate::ui::kit::reset();
    }

    #[test]
    fn a_click_on_a_tile_picks_that_offer() {
        let (top, card, plan) = offer_tiles();
        assert_eq!(
            click(&top, &card, plan.tiles[0]).action,
            Some(Action::Offer(Offer::SlowDown))
        );
    }

    #[test]
    fn every_card_draws_in_every_theme() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for (name, i, card) in cards() {
                let n = draw_headless(&top(&i), &card, kind, 1920.0);
                assert!(n > 20, "{name} {kind:?}: {n}");
            }
        }
    }

    #[test]
    fn hit_areas_are_at_least_44() {
        for w in [1920.0, 1440.0] {
            let c = content(w);
            let back = top_layout(c, "Back to course", 4).back;
            assert!(back.w >= size::HIT_MIN && back.h >= size::HIT_MIN);
            for (name, _, card) in cards() {
                let l = foot_layout(c, &foot_spec(&card, "Back to course"));
                for r in l.left.iter().chain(l.primary.iter()) {
                    assert!(
                        r.w >= size::HIT_MIN && r.h >= size::HIT_MIN,
                        "{name}: {r:?}"
                    );
                }
                if let CardModel::Offers(o) = &card {
                    for r in plan_offers(frame(c).col, o, 0.0).tiles {
                        assert!(r.w >= size::HIT_MIN && r.h >= size::HIT_MIN);
                    }
                }
            }
        }
    }

    #[test]
    fn the_cards_fit_between_the_bars() {
        for w in [1920.0, 1440.0] {
            let c = content(w);
            let col = frame(c).col;
            for (name, _, card) in cards() {
                let h = match &card {
                    CardModel::Instruction(i) => plan_instruction(col, i, 0.0).bottom,
                    CardModel::Between(_) => plan_between(col, 0.0).bottom,
                    CardModel::Offers(o) => plan_offers(col, o, 0.0).bottom,
                    CardModel::Result(r) => plan_result(col, r, 0.0).bottom,
                    CardModel::Drill(_) => plan_drill(col, 0.0).bottom,
                };
                assert!(h <= col.h, "{name} at {w}: {h} > {}", col.h);
            }
        }
    }

    #[test]
    fn a_long_title_is_ellipsized_in_the_top_bar_and_the_cards() {
        let c = Course {
            title: LONG.into(),
            ..course("x")
        };
        let mut c2 = c.clone();
        c2.units[0].lessons[0].title = LONG.into();
        let i = Identity::new(&c2, "find-c", Leave::Course, None, false);
        let t = top(&i);
        for w in [1920.0, 1440.0] {
            let l = top_layout(content(w), t.leave.label(), t.cells.len());
            let name = shown(&t.title, TextStyle::H3, l.title.w);
            assert!(text_width(&name, TextStyle::H3) <= l.title.w + 0.5);
            assert!(w > 1500.0 || name.len() < LONG.len());
            assert!(l.title.right() <= l.cells[0].x && l.back.right() <= l.title.x);
        }
        let card = CardModel::Instruction(instruction_card(
            &i,
            rung(0.7, false),
            None,
            Steps {
                passed: 0,
                total: 3,
            },
        ));
        let CardModel::Instruction(ic) = &card else {
            unreachable!()
        };
        let col = frame(content(1920.0)).col;
        let style = fit_style(&ic.headline, col.w, &HEADLINES);
        assert!(text_width(&shown(&ic.headline, style, col.w), style) <= col.w + 0.5);
        for kind in [ThemeKind::Dark, ThemeKind::Light] {
            assert!(draw_headless(&t, &card, kind, 1440.0) > 30);
        }
    }

    #[test]
    fn the_step_strip_has_one_cell_per_step_inside_its_column() {
        let l = top_layout(content(1920.0), "Back to course", 9);
        assert_eq!(l.cells.len(), 9);
        assert!(l.cells.windows(2).all(|w| w[0].right() < w[1].x));
        assert!(
            l.cells
                .iter()
                .all(|r| r.w > 0.0 && r.right() <= l.caption.right() + 0.5)
        );
    }

    fn draw_headless(top: &TopBar, card: &CardModel, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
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
                    draw(top, card, false, content(window));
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

    fn render_png(
        top: &TopBar,
        card: &CardModel,
        kind: ThemeKind,
        window: f32,
    ) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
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
                    draw(top, card, true, content(window));
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::kit::reset();
        image
    }

    /// `LESSON_PNG_DIR=/abs/dir cargo test -p neothesia write_lesson_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_lesson_pngs() {
        let out = std::env::var_os("LESSON_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set LESSON_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let all = cards();
        let find = |name: &str| all.iter().find(|(n, ..)| *n == name).unwrap();
        for (name, file, kind) in [
            (
                "instruction",
                "lesson-instruction-dark.png",
                ThemeKind::Dark,
            ),
            ("pass", "lesson-between-pass-dark.png", ThemeKind::Dark),
            ("miss", "lesson-between-miss-dark.png", ThemeKind::Dark),
            ("offers", "lesson-offers-dark.png", ThemeKind::Dark),
            ("result", "lesson-result-dark.png", ThemeKind::Dark),
            ("drill", "lesson-drill-result-light.png", ThemeKind::Light),
        ] {
            let (_, i, card) = find(name);
            render_png(&top(i), card, kind, 1920.0)
                .save(out.join(file))
                .unwrap();
        }
        let i = ident("hot-cross", Leave::Course, true);
        let card = CardModel::Instruction(instruction_card(
            &i,
            rung(0.7, false),
            None,
            Steps {
                passed: 0,
                total: 3,
            },
        ));
        render_png(
            &top_bar(
                &i,
                Steps {
                    passed: 0,
                    total: 3,
                },
            ),
            &card,
            ThemeKind::Dark,
            1920.0,
        )
        .save(out.join("lesson-mic-dark.png"))
        .unwrap();
    }
}
