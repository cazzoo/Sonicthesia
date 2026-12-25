//! The Learn page's layout and painting: Today's session and the course list. Pure of
//! `Context`: it reads a [`LearnView`] and says what the player chose, so tests can drive it
//! headless.

use neothesia_core::design::studio::{TextStyle, ThemeKind, radius, size, space};

use super::data::{
    CourseCardView, CourseTag, LearnView, PlanItemView, TodayState, WEEKDAYS, WeekCell, part_label,
    session_headline,
};
use crate::course::PracticePart;
use crate::gfx::{
    KeyCode, draw_rounded_rectangle, draw_rounded_rectangle_corners, draw_rounded_rectangle_lines,
    draw_shadow, draw_styled, draw_styled_ellipsized, drop_parts, text_width, wrap_lines,
    wrap_whole,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha,
};
use crate::ui::kit::containers::scroll_area_on;
use crate::ui::kit::display::{
    ChipTone, ICON_PILL_H, art_fill, card_shadow, chip, chip_width, icon_pill, icon_pill_width,
    key_stripes, paint_card, star_rating, tone_color, tone_fill,
};
use crate::ui::kit::focus;
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::interact;
use crate::ui::kit::progress::progress_bar;
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_width};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};

pub const TAB_TODAY: usize = 0;
pub const TAB_COURSES: usize = 1;
const TABS: [&str; 2] = ["Today", "Courses"];

const HEADER_H: f32 = 52.0;
const GRID_GAP: f32 = 28.0;
const PAGE_BOTTOM: f32 = 44.0;
const LEFT_FR: f32 = 1.6;
const PLAN_PAD: f32 = 36.0;
const PLAN_GAP: f32 = 22.0;
const OVERLINE_H: f32 = 20.0;
const OVERLINE_GAP: f32 = 8.0;
const ROW_H: f32 = 148.0;
const ROW_GAP: f32 = 14.0;
const ROW_PAD_X: f32 = 26.0;
const ROW_RADIUS: f32 = 14.0;
const NUMBER_D: f32 = 52.0;
const NUMBER_GAP: f32 = 20.0;
const TIME_W: f32 = 60.0;
const START_H: f32 = 56.0;
const FIRST_BAND_H: f32 = 200.0;
const FIRST_BAND_RADIUS: f32 = 16.0;
const DONE_CIRCLE: f32 = 72.0;
const SIDE_PAD: f32 = 28.0;
const SIDE_GAP: f32 = 16.0;
const SIDE_HEAD_H: f32 = size::HIT_MIN;
const WEEK_GAP: f32 = 10.0;
const WEEK_LETTER_H: f32 = 20.0;
const WEEK_CELL_H: f32 = 44.0;
const WEEK_CELL_RADIUS: f32 = 12.0;
const NOTE_LINES: usize = 2;
const COURSE_BAND_H: f32 = 120.0;
const COURSE_BAND_RADIUS: f32 = 14.0;
const NEXT_ROW_H: f32 = 80.0;
const NEXT_ROW_RADIUS: f32 = 12.0;
const BAR_ROW_H: f32 = 24.0;
const CARD_BAND_H: f32 = 180.0;
const CARD_PAD_X: f32 = 28.0;
const CARD_PAD_Y: f32 = 26.0;
const CARD_GAP: f32 = 12.0;
const CARD_COLS: usize = 3;
/// Below this card width the "next" line moves above the button row.
const CARD_STACK_BELOW: f32 = 440.0;
const BANNER_H: f32 = 104.0;
const REWARD: &str = "+50 XP";
const FIRST_TITLE: &str = "Your first session starts with one lesson";
const FIRST_BODY: &str = "Find middle C and play your first notes. It takes about five minutes, and the song waits for you.";
const DONE_TITLE: &str = "Done for today";
const DONE_BODY: &str = "Tomorrow's session is ready at midnight. Keep playing songs any time; they count for XP and the streak.";
const NO_COURSES_TITLE: &str = "No courses yet";
const NO_COURSES_BODY: &str = "The built-in course couldn't be loaded. Your own courses go in the courses folder, and shared ones come from Community.";
const WEEK_NOTE: &str = "Today isn't counted yet. Any song or lesson keeps the streak going.";
const WEEK_NOTE_DONE: &str = "Today's streak day is in. Keep playing any time.";
const ENTER_HINT: &str = "Enter start";
const BANNER_TITLE: &str = "More courses from the community";
const BANNER_BODY: &str = "Players share their own lesson paths. Add one and it shows up here.";

fn id(name: &str) -> WidgetId {
    WidgetId::new("learn").with(name)
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The other tab was picked (`TAB_TODAY` or `TAB_COURSES`).
    pub tab: Option<usize>,
    /// "Start session", or the first lesson's button.
    pub start: bool,
    /// A course card or "Open course", by course id.
    pub open_course: Option<String>,
    /// "Share" on one of the player's own courses, by course id.
    pub share: Option<String>,
    pub community: bool,
    pub library: bool,
    /// "Try again" when no courses were found.
    pub reload: bool,
}

impl Outcome {
    /// Keep what either frame chose.
    pub fn absorb(&mut self, other: Outcome) {
        self.tab = other.tab.or(self.tab);
        self.start |= other.start;
        self.open_course = other.open_course.or(self.open_course.take());
        self.share = other.share.or(self.share.take());
        self.community |= other.community;
        self.library |= other.library;
        self.reload |= other.reload;
    }
}

// ---------------------------------------------------------------- copy

fn tag_label(tag: CourseTag) -> &'static str {
    match tag {
        CourseTag::BuiltIn => "Built-in",
        CourseTag::Community => "Community",
        CourseTag::Yours => "Yours",
    }
}

fn tag_tone(tag: CourseTag) -> ChipTone {
    match tag {
        CourseTag::BuiltIn => ChipTone::Accent,
        CourseTag::Community => ChipTone::Info,
        CourseTag::Yours => ChipTone::Success,
    }
}

fn part_tone(part: PracticePart) -> ChipTone {
    match part {
        PracticePart::WarmUp => ChipTone::Neutral,
        PracticePart::Review => ChipTone::Info,
        PracticePart::New => ChipTone::Accent,
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "3 units · 14 lessons".
pub fn size_label(card: &CourseCardView) -> String {
    format!(
        "{} \u{b7} {}",
        plural(card.units, "unit", "units"),
        plural(card.lessons, "lesson", "lessons")
    )
}

/// "4 of 14" with "lessons" when `long`; "Not started" before the first lesson.
pub fn progress_text(card: &CourseCardView, long: bool) -> String {
    if card.done == 0 {
        return "Not started".to_string();
    }
    let tail = if long { " lessons" } else { "" };
    format!("{} of {}{tail}", card.done, card.lessons)
}

/// The primary button's label on the brand-new player's card.
pub fn first_lesson_label(title: &str) -> String {
    format!("Start \u{201c}{title}\u{201d}")
}

fn session_overline(weekday: u8) -> String {
    format!(
        "{} \u{b7} today's session",
        WEEKDAYS[weekday.min(6) as usize]
    )
}

/// What finishing the session earns, worded for `steps` steps.
pub fn reward_text(steps: usize) -> String {
    let which = match steps {
        0 | 1 => "this step",
        2 => "both",
        _ => "all three",
    };
    format!("Finish {which} for {REWARD} and today's streak day.")
}

/// "+50 XP · 3-day streak"; a part that is zero is left out.
pub fn done_line(xp: u32, streak: u32) -> String {
    let parts = [
        (xp > 0).then(|| format!("+{xp} XP")),
        (streak > 0).then(|| format!("{streak}-day streak")),
    ];
    parts
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

fn week_note(cell: WeekCell) -> &'static str {
    if cell == WeekCell::TodayDone {
        WEEK_NOTE_DONE
    } else {
        WEEK_NOTE
    }
}

fn days_in_a_row(streak: u32) -> Option<String> {
    (streak > 0).then(|| {
        format!(
            "{streak} {} in a row",
            if streak == 1 { "day" } else { "days" }
        )
    })
}

/// Index of the course card that is in progress (the first one with a lesson done).
fn primary_card(cards: &[CourseCardView]) -> Option<usize> {
    cards.iter().position(|c| c.done > 0 && c.cta == "Continue")
}

// ---------------------------------------------------------------- layout

fn page_x(content: Rect) -> f32 {
    content.x + space::PAGE_X
}

fn page_w(content: Rect) -> f32 {
    (content.w - 2.0 * space::PAGE_X).max(0.0)
}

/// The header row: the title, the tabs and (on Today) the streak pill.
pub fn header_rect(content: Rect) -> Rect {
    Rect::new(
        page_x(content),
        content.y + space::PAGE_TOP,
        page_w(content),
        HEADER_H,
    )
}

pub fn tabs_rect(content: Rect) -> Rect {
    let h = header_rect(content);
    let x = h.x + text_width("Learn", TextStyle::H1) + 36.0;
    Rect::new(x, h.y, segmented_fit_width(&TABS, false), HEADER_H)
}

/// Where the grid starts and the height it fills at least.
fn grid_top(content: Rect) -> f32 {
    header_rect(content).bottom() + GRID_GAP
}

fn grid_min_h(content: Rect) -> f32 {
    (content.y + content.h - PAGE_BOTTOM - grid_top(content)).max(0.0)
}

fn left_width(content: Rect) -> f32 {
    (page_w(content) - GRID_GAP) * LEFT_FR / (LEFT_FR + 1.0)
}

/// The brand-new player's headline and body, wrapped for the card's inner width.
fn first_lines(inner_w: f32) -> (Vec<String>, Vec<String>) {
    (
        wrap_lines(FIRST_TITLE, TextStyle::H1, inner_w, Some(2)),
        wrap_lines(FIRST_BODY, TextStyle::Body, inner_w, Some(3)),
    )
}

/// The plan card's headline: one line, or two when "3 short steps, about 10 min" needs them.
fn plan_head_lines(items: &[PlanItemView], inner_w: f32) -> Vec<String> {
    let minutes: Vec<u8> = items.iter().map(|i| i.minutes).collect();
    wrap_lines(&session_headline(&minutes), TextStyle::H1, inner_w, Some(2))
}

fn lines_h(lines: usize, style: TextStyle) -> f32 {
    lines as f32 * style.spec().line_height
}

fn head_h() -> f32 {
    2.0 * PLAN_PAD + OVERLINE_H + OVERLINE_GAP
}

/// The plan card's height when nothing stretches it.
fn left_natural_h(today: &TodayState, left_w: f32) -> f32 {
    let inner_w = left_w - 2.0 * PLAN_PAD;
    let h1 = TextStyle::H1.spec().line_height;
    match today {
        TodayState::Plan(items) => {
            let n = items.len() as f32;
            head_h()
                + lines_h(plan_head_lines(items, inner_w).len(), TextStyle::H1)
                + PLAN_GAP
                + n * ROW_H
                + (n - 1.0).max(0.0) * ROW_GAP
                + PLAN_GAP
                + START_H
        }
        TodayState::FirstLesson { .. } => {
            let (title, body) = first_lines(inner_w);
            head_h()
                + FIRST_BAND_H
                + PLAN_GAP
                + lines_h(title.len(), TextStyle::H1)
                + 10.0
                + lines_h(body.len(), TextStyle::Body)
                + PLAN_GAP
                + START_H
                + 12.0
                + size::HIT_MIN
        }
        TodayState::Done { .. } => {
            let body = wrap_lines(DONE_BODY, TextStyle::Small, inner_w, None).len();
            head_h()
                + DONE_CIRCLE
                + 18.0
                + h1
                + 8.0
                + lines_h(1, TextStyle::Small)
                + 8.0
                + lines_h(body, TextStyle::Small)
                + PLAN_GAP
                + START_H
        }
    }
}

fn week_h() -> f32 {
    2.0 * SIDE_PAD
        + SIDE_HEAD_H
        + SIDE_GAP
        + WEEK_LETTER_H
        + 8.0
        + WEEK_CELL_H
        + SIDE_GAP
        + lines_h(NOTE_LINES, TextStyle::Small)
}

/// What the Your course card says under its bar: the unit line (when there is one) and the lesson.
pub struct NextText {
    pub unit: Option<String>,
    pub lesson: String,
}

fn next_text(view: &LearnView) -> Option<NextText> {
    let (course, your) = view.your_card()?;
    Some(match &your.next_up {
        Some((unit, lesson)) => NextText {
            unit: Some(unit.clone()),
            lesson: lesson.clone(),
        },
        None => NextText {
            unit: None,
            lesson: course.next.clone(),
        },
    })
}

fn open_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Open course",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

/// The "next up" row's lines beside the Open button, and the row's height.
struct NextRow {
    unit: Vec<String>,
    lesson: Vec<String>,
    h: f32,
}

fn next_row(text: &NextText, card_w: f32) -> NextRow {
    let tw = (card_w - 2.0 * SIDE_PAD - 18.0 - 18.0 - button_width(&open_props()) - 16.0).max(0.0);
    let unit = text.unit.as_deref().map_or_else(Vec::new, |u| {
        wrap_whole(u, TextStyle::Caption, tw, 2)
            .unwrap_or_else(|| vec![drop_parts(u, |t| text_width(t, TextStyle::Caption) <= tw)])
    });
    let lesson = wrap_lines(&text.lesson, TextStyle::BodyStrong, tw, Some(2));
    let text_h =
        lines_h(unit.len(), TextStyle::Caption) + lines_h(lesson.len(), TextStyle::BodyStrong);
    NextRow {
        unit,
        lesson,
        h: NEXT_ROW_H.max(text_h + 2.0 * space::S16),
    }
}

fn course_card_natural_h(next_h: f32) -> f32 {
    2.0 * SIDE_PAD
        + SIDE_HEAD_H
        + SIDE_GAP
        + COURSE_BAND_H
        + SIDE_GAP
        + TextStyle::H2.spec().line_height
        + CARD_GAP
        + BAR_ROW_H
        + SIDE_GAP
        + next_h
}

/// Today's two columns.
#[derive(Clone, Debug, PartialEq)]
pub struct TodayLayout {
    /// Below the rail width the sidebar is a rail and the columns are narrower.
    pub rail: bool,
    pub left: Rect,
    pub right: Rect,
    pub week: Rect,
    pub course: Rect,
    /// The page's height, for the scroll area.
    pub height: f32,
    /// The plan card's headline lines (1 or 2).
    head_lines: usize,
}

impl TodayLayout {
    /// The step rows and the Start button of the plan card (`items` steps).
    pub fn plan(&self, items: usize) -> PlanParts {
        plan_parts(self.left, self.head_lines, items)
    }
}

/// The Today layout for `content`: a 1.6fr and a 1fr column filling the window's height.
pub fn today_layout(content: Rect, today: &TodayState, next: Option<&NextText>) -> TodayLayout {
    let rail = content.w < size::RAIL_BELOW_WIDTH;
    let left_w = left_width(content);
    let top = grid_top(content);
    let right_w = (page_w(content) - left_w - GRID_GAP).max(0.0);
    let next_h = next.map_or(NEXT_ROW_H, |n| next_row(n, right_w).h);
    let right_natural = week_h() + GRID_GAP + course_card_natural_h(next_h);
    let grid_h = grid_min_h(content)
        .max(left_natural_h(today, left_w))
        .max(right_natural);
    let x = page_x(content);
    let left = Rect::new(x, top, left_w, grid_h);
    let right = Rect::new(
        left.right() + GRID_GAP,
        top,
        (page_w(content) - left_w - GRID_GAP).max(0.0),
        grid_h,
    );
    let week = Rect::new(right.x, top, right.w, week_h());
    let course = Rect::new(
        right.x,
        week.bottom() + GRID_GAP,
        right.w,
        (grid_h - week_h() - GRID_GAP).max(0.0),
    );
    let height = left.bottom() + PAGE_BOTTOM - content.y;
    let head_lines = match today {
        TodayState::Plan(items) => plan_head_lines(items, left_w - 2.0 * PLAN_PAD).len(),
        _ => 1,
    };
    TodayLayout {
        rail,
        left,
        right,
        week,
        course,
        height,
        head_lines,
    }
}

/// Where the plan card's pieces sit.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanParts {
    pub rows: Vec<Rect>,
    pub start: Rect,
}

fn plan_parts(card: Rect, head_lines: usize, items: usize) -> PlanParts {
    let inner = card.inset(PLAN_PAD);
    let y = card.y + head_h() + lines_h(head_lines, TextStyle::H1) + PLAN_GAP;
    let rows = (0..items)
        .map(|i| Rect::new(inner.x, y + i as f32 * (ROW_H + ROW_GAP), inner.w, ROW_H))
        .collect();
    let props = start_props();
    let start = Rect::new(
        inner.x,
        card.bottom() - PLAN_PAD - START_H,
        button_width(&props),
        START_H,
    );
    PlanParts { rows, start }
}

fn start_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Start session",
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        icon: Some(Icon::Play),
        ..ButtonProps::default()
    }
}

/// What sits beside the Start button: the reward wording (wrapped when it must) and, when it
/// all fits, the "Enter start" hint.
#[derive(Clone, Debug, PartialEq)]
pub struct BottomRow {
    pub reward: Vec<String>,
    pub reward_x: f32,
    pub hint_x: Option<f32>,
}

pub fn bottom_row(start: Rect, inner_right: f32, reward: &str) -> BottomRow {
    let reward_x = start.right() + 24.0;
    let hint_w = text_width(ENTER_HINT, TextStyle::Caption);
    let hint_x = inner_right - hint_w;
    if text_width(reward, TextStyle::Small) <= hint_x - 24.0 - reward_x {
        return BottomRow {
            reward: vec![reward.to_string()],
            reward_x,
            hint_x: Some(hint_x),
        };
    }
    let lines = wrap_lines(
        reward,
        TextStyle::Small,
        (inner_right - reward_x).max(0.0),
        Some(2),
    );
    BottomRow {
        reward: lines,
        reward_x,
        hint_x: None,
    }
}

/// The two equal buttons of the Done card, and the first lesson's full-width button.
fn button_row(card: Rect, n: usize) -> Vec<Rect> {
    let inner = card.inset(PLAN_PAD);
    let y = card.bottom() - PLAN_PAD - START_H;
    let w = (inner.w - 12.0 * (n as f32 - 1.0)) / n as f32;
    (0..n)
        .map(|i| Rect::new(inner.x + i as f32 * (w + 12.0), y, w, START_H))
        .collect()
}

/// The first lesson's "Browse all courses" link, centred at the card's foot.
fn browse_rect(card: Rect) -> Rect {
    let inner = card.inset(PLAN_PAD);
    let w = button_width(&browse_props());
    let h = ButtonSize::Small.height();
    Rect::new(
        inner.x + (inner.w - w) / 2.0,
        card.bottom() - PLAN_PAD - h,
        w,
        h,
    )
}

fn browse_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Browse all courses",
        kind: ButtonKind::Link,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    }
}

/// The first lesson's full-width button: above the link at the card's foot.
fn first_button(card: Rect) -> Rect {
    let inner = card.inset(PLAN_PAD);
    let y = card.bottom() - PLAN_PAD - ButtonSize::Small.height() - 12.0 - START_H;
    Rect::new(inner.x, y, inner.w, START_H)
}

/// The Courses tab: a grid of cards and the banner under it.
#[derive(Clone, Debug, PartialEq)]
pub struct CoursesLayout {
    pub cards: Vec<Rect>,
    pub banner: Rect,
    pub height: f32,
    /// Cards narrower than [`CARD_STACK_BELOW`], or with a "next" line too long to sit beside
    /// the buttons, stack it above them.
    pub stacked: bool,
    pub metrics: CardMetrics,
}

/// What the course cards share so they stay the same height: whether the "next" line moves
/// above the buttons, and how many lines the description and that line need.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardMetrics {
    pub stacked: bool,
    desc_lines: usize,
    next_lines: usize,
}

fn card_metrics(card_w: f32, cards: &[CourseCardView]) -> CardMetrics {
    let w = card_w - 2.0 * CARD_PAD_X;
    let desc_lines = cards
        .iter()
        .map(|c| wrap_lines(&c.description, TextStyle::Small, w, None).len())
        .max()
        .unwrap_or(0)
        .clamp(2, 4);
    // The "next" line sits beside the buttons while it fits whole there.
    let beside = |c: &CourseCardView| {
        let share = if c.shareable {
            button_width(&share_props()) + 12.0
        } else {
            0.0
        };
        w - button_width(&cta_props(c.cta, false)) - 14.0 - share
    };
    let stacked = card_w < CARD_STACK_BELOW
        || cards
            .iter()
            .any(|c| text_width(&c.next, TextStyle::Caption) > beside(c));
    let next_lines = if stacked {
        cards
            .iter()
            .map(|c| wrap_lines(&c.next, TextStyle::Caption, w, Some(2)).len())
            .max()
            .unwrap_or(1)
            .max(1)
    } else {
        1
    };
    CardMetrics {
        stacked,
        desc_lines,
        next_lines,
    }
}

fn card_h(m: &CardMetrics) -> f32 {
    CARD_BAND_H
        + CARD_PAD_Y
        + TextStyle::H2.spec().line_height
        + CARD_GAP
        + lines_h(m.desc_lines, TextStyle::Small)
        + CARD_GAP
        + BAR_ROW_H
        + CARD_GAP
        + if m.stacked {
            lines_h(m.next_lines, TextStyle::Caption) + 8.0
        } else {
            0.0
        }
        + ButtonSize::Medium.height()
        + CARD_PAD_Y
}

pub fn courses_layout(content: Rect, cards: &[CourseCardView]) -> CoursesLayout {
    let n = cards.len();
    let w = page_w(content);
    let card_w = (w - (CARD_COLS as f32 - 1.0) * GRID_GAP) / CARD_COLS as f32;
    let metrics = card_metrics(card_w, cards);
    let stacked = metrics.stacked;
    let h = card_h(&metrics);
    let top = grid_top(content);
    let cards: Vec<Rect> = (0..n)
        .map(|i| {
            let (col, row) = (i % CARD_COLS, i / CARD_COLS);
            Rect::new(
                page_x(content) + col as f32 * (card_w + GRID_GAP),
                top + row as f32 * (h + GRID_GAP),
                card_w,
                h,
            )
        })
        .collect();
    let rows = n.div_ceil(CARD_COLS);
    let grid_bottom = if rows == 0 {
        top
    } else {
        top + rows as f32 * h + (rows as f32 - 1.0) * GRID_GAP
    };
    let banner = Rect::new(page_x(content), grid_bottom + GRID_GAP, w, BANNER_H);
    CoursesLayout {
        cards,
        banner,
        height: banner.bottom() + PAGE_BOTTOM - content.y,
        stacked,
        metrics,
    }
}

/// Where a course card's pieces sit.
#[derive(Clone, Debug, PartialEq)]
pub struct CardParts {
    /// Everything above the button row: a click here opens the course.
    pub hit: Rect,
    pub band: Rect,
    pub title: Rect,
    pub desc: Rect,
    pub bar: Rect,
    pub cta: Rect,
    pub next: Rect,
    pub share: Option<Rect>,
}

fn cta_props(label: &'static str, primary: bool) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind: if primary {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        },
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

fn share_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Share",
        kind: ButtonKind::Link,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    }
}

pub fn card_parts(card: Rect, c: &CourseCardView, m: &CardMetrics) -> CardParts {
    let x = card.x + CARD_PAD_X;
    let w = card.w - 2.0 * CARD_PAD_X;
    let band = Rect::new(card.x, card.y, card.w, CARD_BAND_H);
    let title = Rect::new(
        x,
        band.bottom() + CARD_PAD_Y,
        w,
        TextStyle::H2.spec().line_height,
    );
    let desc = Rect::new(
        x,
        title.bottom() + CARD_GAP,
        w,
        lines_h(m.desc_lines, TextStyle::Small),
    );
    let bar = Rect::new(x, desc.bottom() + CARD_GAP, w, BAR_ROW_H);
    let row_y = card.bottom() - CARD_PAD_Y - ButtonSize::Medium.height();
    let row_h = ButtonSize::Medium.height();
    let cta_w = button_width(&cta_props(c.cta, false));
    let cta = Rect::new(x, row_y, cta_w, row_h);
    let share = c.shareable.then(|| {
        let sw = button_width(&share_props());
        let sh = ButtonSize::Small.height();
        Rect::new(x + w - sw, row_y + (row_h - sh) / 2.0, sw, sh)
    });
    let cap_h = TextStyle::Caption.spec().line_height;
    let next = if m.stacked {
        let h = lines_h(m.next_lines, TextStyle::Caption);
        Rect::new(x, row_y - 8.0 - h, w, h)
    } else {
        let right = share.map_or(x + w, |s| s.x - 12.0);
        let nx = cta.right() + 14.0;
        Rect::new(
            nx,
            row_y + (row_h - cap_h) / 2.0,
            (right - nx).max(0.0),
            cap_h,
        )
    };
    let hit = Rect::new(
        card.x,
        card.y,
        card.w,
        (next.y.min(row_y) - card.y - 6.0).max(0.0),
    );
    CardParts {
        hit,
        band,
        title,
        desc,
        bar,
        cta,
        next,
        share,
    }
}

/// The no-courses card: at the left column's width, as tall as its content.
pub fn empty_layout(content: Rect) -> (Rect, Vec<Rect>) {
    let w = left_width(content);
    let inner_w = w - 2.0 * PLAN_PAD;
    let body = wrap_lines(NO_COURSES_BODY, TextStyle::Body, inner_w, None).len();
    let h = 2.0 * PLAN_PAD
        + TextStyle::H1.spec().line_height
        + 12.0
        + lines_h(body, TextStyle::Body)
        + 28.0
        + START_H;
    let card = Rect::new(page_x(content), grid_top(content), w, h);
    (card, button_row(card, 2))
}

// ---------------------------------------------------------------- painting

pub(crate) fn card_chrome(rect: Rect) {
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::CARD, s);
    }
    paint_card(rect, false);
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CARD,
            1.0,
            c(theme().border),
        );
    }
}

fn text_top(rect: Rect, style: TextStyle) -> f32 {
    rect.y + (rect.h - style.spec().line_height) / 2.0
}

/// A button; true when it was clicked.
fn press(name: &str, rect: Rect, props: &ButtonProps) -> bool {
    button(id(name), rect, props).clicked
}

/// Draw the page inside `content` (it scrolls when taller) and say what the player chose.
pub fn draw(view: &LearnView, tab: usize, content: Rect) -> Outcome {
    let mut out = Outcome::default();
    let today = view.today.as_ref().filter(|_| !view.cards.is_empty());
    let next = next_text(view);
    let height = match (tab, today) {
        (_, None) => content.h,
        (TAB_COURSES, _) => courses_layout(content, &view.cards).height,
        (_, Some(t)) => today_layout(content, t, next.as_ref()).height,
    };
    scroll_area_on(
        id("scroll"),
        content,
        height.max(content.h),
        theme().bg,
        |origin| {
            let page = Rect::new(origin.x, origin.y, origin.w, content.h);
            header(view, tab, page, today.is_some(), &mut out);
            match (tab, today) {
                (_, None) => no_courses(page, &mut out),
                (TAB_COURSES, _) => courses_tab(view, page, &mut out),
                (_, Some(t)) => today_tab(view, t, page, &mut out),
            }
        },
    );
    // The key comes last: a focused button takes Enter before the page does.
    if tab == TAB_TODAY
        && matches!(
            today,
            Some(TodayState::Plan(_) | TodayState::FirstLesson { .. })
        )
        && focus::consume_unclaimed(KeyCode::Enter)
    {
        out.start = true;
    }
    out
}

fn header(view: &LearnView, tab: usize, page: Rect, has_courses: bool, out: &mut Outcome) {
    let p = theme();
    let h = header_rect(page);
    draw_styled(
        "Learn",
        h.x,
        text_top(h, TextStyle::H1),
        TextStyle::H1,
        c(p.text),
    );
    let mut selected = tab;
    let res = segmented_fit(
        id("tabs"),
        tabs_rect(page),
        &TABS,
        &mut selected,
        false,
        true,
    );
    if res.clicked && selected != tab {
        out.tab = Some(selected);
    }
    if tab == TAB_TODAY
        && has_courses
        && let Some(label) = crate::scene::profile::data::streak_pill(view.streak)
    {
        let x = h.right() - icon_pill_width(&label, true);
        let y = h.y + (h.h - ICON_PILL_H) / 2.0;
        icon_pill(
            None,
            (x, y),
            &label,
            Some((Icon::Flame, tone_color(ChipTone::Accent))),
            tone_fill(ChipTone::Neutral),
            c(p.text),
        );
    }
}

// ---------------------------------------------------------------- Today

fn today_tab(view: &LearnView, today: &TodayState, page: Rect, out: &mut Outcome) {
    let l = today_layout(page, today, next_text(view).as_ref());
    card_chrome(l.left);
    let inner = l.left.inset(PLAN_PAD);
    draw_styled(
        &session_overline(view.weekday),
        inner.x,
        l.left.y + PLAN_PAD,
        TextStyle::Overline,
        c(theme().text_muted),
    );
    match today {
        TodayState::Plan(items) => plan_card(&l, items, out),
        TodayState::FirstLesson { title, .. } => first_lesson_card(l.left, title, out),
        TodayState::Done { xp, streak } => done_card(l.left, *xp, *streak, out),
    }
    week_card(view, l.week);
    your_course_card(view, l.course, out);
}

fn headline_y(card: Rect) -> f32 {
    card.y + PLAN_PAD + OVERLINE_H + OVERLINE_GAP
}

fn plan_card(l: &TodayLayout, items: &[PlanItemView], out: &mut Outcome) {
    let p = theme();
    let card = l.left;
    let inner = card.inset(PLAN_PAD);
    for (i, line) in plan_head_lines(items, inner.w).iter().enumerate() {
        draw_styled(
            line,
            inner.x,
            headline_y(card) + lines_h(i, TextStyle::H1),
            TextStyle::H1,
            c(p.text),
        );
    }
    let parts = l.plan(items.len());
    for (item, row) in items.iter().zip(&parts.rows) {
        plan_row(item, *row);
    }
    out.start |= press("start", parts.start, &start_props());
    let reward = reward_text(items.len());
    let b = bottom_row(parts.start, inner.right(), &reward);
    let line_h = TextStyle::Small.spec().line_height;
    let top = parts.start.y + (parts.start.h - b.reward.len() as f32 * line_h) / 2.0;
    for (i, line) in b.reward.iter().enumerate() {
        reward_line(line, b.reward_x, top + i as f32 * line_h);
    }
    if let Some(x) = b.hint_x {
        draw_styled(
            ENTER_HINT,
            x,
            text_top(parts.start, TextStyle::Caption),
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
}

/// A reward line with the XP amount in the text colour, the rest muted.
fn reward_line(line: &str, x: f32, y: f32) {
    let p = theme();
    let style = TextStyle::Small;
    match line.find(REWARD) {
        Some(at) => {
            let (before, rest) = line.split_at(at);
            let after = &rest[REWARD.len()..];
            let mut x = x;
            x += draw_styled(before, x, y, style, c(p.text_muted));
            x += draw_styled(REWARD, x, y, style, c(p.text));
            draw_styled(after, x, y, style, c(p.text_muted));
        }
        None => {
            draw_styled(line, x, y, style, c(p.text_muted));
        }
    }
}

fn plan_row(item: &PlanItemView, row: Rect) {
    let p = theme();
    draw_rounded_rectangle(row.x, row.y, row.w, row.h, ROW_RADIUS, c(p.surface_raised));
    let cy = row.y + row.h / 2.0;
    let cx = row.x + ROW_PAD_X + NUMBER_D / 2.0;
    let (fill, fg) = if item.number == 1 {
        (c(p.accent_soft), c(p.accent_text))
    } else {
        (c(p.bg), c(p.text))
    };
    crate::gfx::draw_circle(cx, cy, NUMBER_D / 2.0, fill);
    let n = item.number.to_string();
    draw_styled(
        &n,
        cx - text_width(&n, TextStyle::H3) / 2.0,
        cy - TextStyle::H3.spec().line_height / 2.0,
        TextStyle::H3,
        fg,
    );

    let text_x = row.x + ROW_PAD_X + NUMBER_D + NUMBER_GAP;
    let time_x = row.right() - ROW_PAD_X - TIME_W;
    let text_w = (time_x - 16.0 - text_x).max(0.0);
    let block_h =
        36.0 + 6.0 + TextStyle::H2.spec().line_height + 6.0 + TextStyle::Small.spec().line_height;
    let top = row.y + (row.h - block_h) / 2.0;
    let label = part_label(item.part);
    let chip_rect = chip((text_x, top), label, part_tone(item.part), false);
    let why_x = chip_rect.right() + 10.0;
    draw_styled_ellipsized(
        &item.why,
        why_x,
        chip_rect.y + (chip_rect.h - TextStyle::Caption.spec().line_height) / 2.0,
        (text_x + text_w - why_x).max(0.0),
        TextStyle::Caption,
        c(p.text_muted),
    );
    let title_y = top + 36.0 + 6.0;
    draw_styled_ellipsized(
        &item.title,
        text_x,
        title_y,
        text_w,
        TextStyle::H2,
        c(p.text),
    );
    let meta_y = title_y + TextStyle::H2.spec().line_height + 6.0;
    let mut meta_w = draw_styled_ellipsized(
        &item.meta,
        text_x,
        meta_y,
        text_w,
        TextStyle::Small,
        c(p.text_muted),
    );
    if let Some(stars) = item
        .best_stars
        .filter(|_| item.part == PracticePart::Review)
    {
        let best = " \u{b7} best ";
        meta_w += draw_styled(
            best,
            text_x + meta_w,
            meta_y,
            TextStyle::Small,
            c(p.text_muted),
        );
        if meta_w + 3.0 * 15.0 <= text_w {
            star_rating(text_x + meta_w, meta_y + 3.0, 15.0, stars, 3);
        }
    }
    // "~5" over "min", right-aligned.
    let time = format!("~{}", item.minutes);
    let right = row.right() - ROW_PAD_X;
    let h3 = TextStyle::H3.spec().line_height;
    let cap = TextStyle::Caption.spec().line_height;
    let ty = cy - (h3 + 4.0 + cap) / 2.0;
    draw_styled(
        &time,
        right - text_width(&time, TextStyle::H3),
        ty,
        TextStyle::H3,
        c(p.text),
    );
    draw_styled(
        "min",
        right - text_width("min", TextStyle::Caption),
        ty + h3 + 4.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

fn first_lesson_card(card: Rect, title: &str, out: &mut Outcome) {
    let p = theme();
    let inner = card.inset(PLAN_PAD);
    let band = Rect::new(inner.x, headline_y(card), inner.w, FIRST_BAND_H);
    draw_rounded_rectangle(
        band.x,
        band.y,
        band.w,
        band.h,
        FIRST_BAND_RADIUS,
        art_fill(ChipTone::Accent),
    );
    key_stripes(band, ChipTone::Accent);
    let (head, body) = first_lines(inner.w);
    let mut y = band.bottom() + PLAN_GAP;
    for line in &head {
        draw_styled(line, inner.x, y, TextStyle::H1, c(p.text));
        y += TextStyle::H1.spec().line_height;
    }
    y += 10.0;
    for line in &body {
        draw_styled(line, inner.x, y, TextStyle::Body, c(p.text_muted));
        y += TextStyle::Body.spec().line_height;
    }
    let label = first_lesson_label(title);
    let props = ButtonProps {
        label: &label,
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        ..ButtonProps::default()
    };
    out.start |= press("start", first_button(card), &props);
    if press("browse", browse_rect(card), &browse_props()) {
        out.tab = Some(TAB_COURSES);
    }
}

fn done_card(card: Rect, xp: u32, streak: u32, out: &mut Outcome) {
    let p = theme();
    let inner = card.inset(PLAN_PAD);
    let cy = headline_y(card) + DONE_CIRCLE / 2.0;
    crate::gfx::draw_circle(
        inner.x + DONE_CIRCLE / 2.0,
        cy,
        DONE_CIRCLE / 2.0,
        tone_fill(ChipTone::Success),
    );
    draw_icon(
        Icon::Check,
        inner.x + DONE_CIRCLE / 2.0,
        cy,
        34.0,
        tone_color(ChipTone::Success),
    );
    let mut y = headline_y(card) + DONE_CIRCLE + 18.0;
    draw_styled(DONE_TITLE, inner.x, y, TextStyle::H1, c(p.text));
    y += TextStyle::H1.spec().line_height + 8.0;
    draw_styled(
        &done_line(xp, streak),
        inner.x,
        y,
        TextStyle::Small,
        c(p.text_muted),
    );
    y += TextStyle::Small.spec().line_height + 8.0;
    for line in wrap_lines(DONE_BODY, TextStyle::Small, inner.w, None) {
        draw_styled(&line, inner.x, y, TextStyle::Small, c(p.text_muted));
        y += TextStyle::Small.spec().line_height;
    }
    let rects = button_row(card, 2);
    let more = ButtonProps {
        label: "Practice more",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Large,
        ..ButtonProps::default()
    };
    let library = ButtonProps {
        label: "Open Library",
        ..more
    };
    if press("more", rects[0], &more) {
        out.tab = Some(TAB_COURSES);
    }
    out.library |= press("library", rects[1], &library);
}

/// The first letters of the week, Monday first.
const LETTERS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

/// The week card's cells, and the head and note around them.
pub fn week_cells_rects(card: Rect) -> [Rect; 7] {
    let inner = card.inset(SIDE_PAD);
    let w = (inner.w - 6.0 * WEEK_GAP) / 7.0;
    let y = inner.y + SIDE_HEAD_H + SIDE_GAP + WEEK_LETTER_H + 8.0;
    std::array::from_fn(|i| Rect::new(inner.x + i as f32 * (w + WEEK_GAP), y, w, WEEK_CELL_H))
}

fn week_card(view: &LearnView, card: Rect) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(SIDE_PAD);
    let head = Rect::new(inner.x, inner.y, inner.w, SIDE_HEAD_H);
    draw_styled(
        "This week",
        head.x,
        text_top(head, TextStyle::H2),
        TextStyle::H2,
        c(p.text),
    );
    if let Some(t) = days_in_a_row(view.streak) {
        let w = text_width(&t, TextStyle::Small);
        draw_styled(
            &t,
            head.right() - w,
            text_top(head, TextStyle::Small),
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    let cells = week_cells_rects(card);
    for (i, (cell, rect)) in view.week.iter().zip(cells).enumerate() {
        let lw = text_width(LETTERS[i], TextStyle::Caption);
        draw_styled(
            LETTERS[i],
            rect.x + (rect.w - lw) / 2.0,
            rect.y - 8.0 - WEEK_LETTER_H,
            TextStyle::Caption,
            c(p.text_muted),
        );
        match cell {
            WeekCell::Played | WeekCell::TodayDone => {
                draw_rounded_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    WEEK_CELL_RADIUS,
                    c(p.accent),
                );
                draw_icon(
                    Icon::Check,
                    rect.x + rect.w / 2.0,
                    rect.y + rect.h / 2.0,
                    22.0,
                    c(p.on_accent),
                );
            }
            WeekCell::TodayOpen => {
                draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, WEEK_CELL_RADIUS, c(p.bg));
                draw_rounded_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    WEEK_CELL_RADIUS,
                    2.0,
                    c(p.accent),
                );
            }
            WeekCell::Missed | WeekCell::Future => {
                draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, WEEK_CELL_RADIUS, c(p.bg));
            }
        }
    }
    let note_y = cells[0].bottom() + SIDE_GAP;
    let note = week_note(view.week[view.weekday.min(6) as usize]);
    for (i, line) in wrap_lines(note, TextStyle::Small, inner.w, Some(NOTE_LINES))
        .iter()
        .enumerate()
    {
        draw_styled(
            line,
            inner.x,
            note_y + i as f32 * TextStyle::Small.spec().line_height,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
}

fn your_course_card(view: &LearnView, card: Rect, out: &mut Outcome) {
    let Some((course, _)) = view.your_card() else {
        return;
    };
    let p = theme();
    card_chrome(card);
    let inner = card.inset(SIDE_PAD);
    let head = Rect::new(inner.x, inner.y, inner.w, SIDE_HEAD_H);
    draw_styled(
        "Your course",
        head.x,
        text_top(head, TextStyle::H2),
        TextStyle::H2,
        c(p.text),
    );
    let all = ButtonProps {
        label: "All courses \u{2192}",
        kind: ButtonKind::Link,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    };
    let all_w = button_width(&all);
    if press(
        "all-courses",
        Rect::new(head.right() - all_w, head.y, all_w, head.h),
        &all,
    ) {
        out.tab = Some(TAB_COURSES);
    }
    let tone = tag_tone(course.tag);
    let band = Rect::new(inner.x, head.bottom() + SIDE_GAP, inner.w, COURSE_BAND_H);
    draw_rounded_rectangle(
        band.x,
        band.y,
        band.w,
        band.h,
        COURSE_BAND_RADIUS,
        art_fill(tone),
    );
    key_stripes(band, tone);
    chip(
        (band.x + 18.0, band.y + 16.0),
        tag_label(course.tag),
        tone,
        false,
    );

    let title_y = band.bottom() + SIDE_GAP;
    draw_styled_ellipsized(
        &course.title,
        inner.x,
        title_y,
        inner.w,
        TextStyle::H2,
        c(p.text),
    );
    let bar_row = Rect::new(
        inner.x,
        title_y + TextStyle::H2.spec().line_height + CARD_GAP,
        inner.w,
        BAR_ROW_H,
    );
    let count = format!("{} of {} lessons", course.done, course.lessons);
    let count_w = text_width(&count, TextStyle::Small);
    draw_styled(
        &count,
        bar_row.right() - count_w,
        text_top(bar_row, TextStyle::Small),
        TextStyle::Small,
        c(p.text_muted),
    );
    let bar = Rect::new(
        bar_row.x,
        bar_row.y + (bar_row.h - 6.0) / 2.0,
        (bar_row.w - count_w - 16.0).max(0.0),
        6.0,
    );
    progress_bar(
        bar,
        course.done as f32 / course.lessons.max(1) as f32,
        ChipTone::Accent,
        None,
        None,
    );

    let next = next_text(view).expect("a course card has next text");
    let lines = next_row(&next, card.w);
    let row = Rect::new(inner.x, bar_row.bottom() + SIDE_GAP, inner.w, lines.h);
    draw_rounded_rectangle(
        row.x,
        row.y,
        row.w,
        row.h,
        NEXT_ROW_RADIUS,
        c(p.surface_raised),
    );
    let open = open_props();
    let open_w = button_width(&open);
    let open_rect = Rect::new(
        row.right() - 18.0 - open_w,
        row.y + (row.h - ButtonSize::Medium.height()) / 2.0,
        open_w,
        ButtonSize::Medium.height(),
    );
    if press("open-course", open_rect, &open) {
        out.open_course = Some(course.id.clone());
    }
    let tx = row.x + 18.0;
    let cap = TextStyle::Caption.spec().line_height;
    let strong = TextStyle::BodyStrong.spec().line_height;
    let mut y = row.y
        + (row.h
            - lines_h(lines.unit.len(), TextStyle::Caption)
            - lines_h(lines.lesson.len(), TextStyle::BodyStrong))
            / 2.0;
    for line in &lines.unit {
        draw_styled(line, tx, y, TextStyle::Caption, c(p.text_muted));
        y += cap;
    }
    for line in &lines.lesson {
        draw_styled(line, tx, y, TextStyle::BodyStrong, c(p.text));
        y += strong;
    }
}

// ---------------------------------------------------------------- Courses

fn courses_tab(view: &LearnView, page: Rect, out: &mut Outcome) {
    let l = courses_layout(page, &view.cards);
    let primary = primary_card(&view.cards);
    for (i, (card, rect)) in view.cards.iter().zip(&l.cards).enumerate() {
        course_card(card, *rect, &l.metrics, primary == Some(i), i, out);
    }
    banner(l.banner, out);
}

fn course_card(
    card: &CourseCardView,
    rect: Rect,
    m: &CardMetrics,
    primary: bool,
    i: usize,
    out: &mut Outcome,
) {
    let p = theme();
    let parts = card_parts(rect, card, m);
    let hit = interact(id("card").with(i), parts.hit, true, false);
    card_chrome(rect);
    let tone = tag_tone(card.tag);
    let r = radius::CARD;
    draw_rounded_rectangle_corners(
        parts.band.x,
        parts.band.y,
        parts.band.w,
        parts.band.h,
        [r, r, 0.0, 0.0],
        art_fill(tone),
    );
    key_stripes(parts.band, tone);
    chip(
        (parts.band.x + 24.0, parts.band.y + 20.0),
        tag_label(card.tag),
        tone,
        false,
    );
    let size = size_label(card);
    chip(
        (
            parts.band.right() - 24.0 - chip_width(&size, false),
            parts.band.y + 20.0,
        ),
        &size,
        ChipTone::Neutral,
        false,
    );
    if hit.hovered {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CARD,
            2.0,
            with_alpha(c(p.accent), 0.5),
        );
    }

    draw_styled_ellipsized(
        &card.title,
        parts.title.x,
        parts.title.y,
        parts.title.w,
        TextStyle::H2,
        c(p.text),
    );
    for (n, line) in wrap_lines(
        &card.description,
        TextStyle::Small,
        parts.desc.w,
        Some(m.desc_lines),
    )
    .iter()
    .enumerate()
    {
        draw_styled(
            line,
            parts.desc.x,
            parts.desc.y + n as f32 * TextStyle::Small.spec().line_height,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    let text = progress_text(card, false);
    let tw = text_width(&text, TextStyle::Small);
    draw_styled(
        &text,
        parts.bar.right() - tw,
        text_top(parts.bar, TextStyle::Small),
        TextStyle::Small,
        c(p.text_muted),
    );
    let bar = Rect::new(
        parts.bar.x,
        parts.bar.y + (parts.bar.h - 6.0) / 2.0,
        (parts.bar.w - tw - 16.0).max(0.0),
        6.0,
    );
    progress_bar(
        bar,
        card.done as f32 / card.lessons.max(1) as f32,
        tone,
        None,
        None,
    );

    for (n, line) in wrap_lines(
        &card.next,
        TextStyle::Caption,
        parts.next.w,
        Some(m.next_lines),
    )
    .iter()
    .enumerate()
    {
        draw_styled(
            line,
            parts.next.x,
            parts.next.y + n as f32 * TextStyle::Caption.spec().line_height,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    let opened = press(
        &format!("cta-{i}"),
        parts.cta,
        &cta_props(card.cta, primary),
    );
    if opened || hit.clicked {
        out.open_course = Some(card.id.clone());
    }
    if let Some(share) = parts.share
        && press(&format!("share-{i}"), share, &share_props())
    {
        out.share = Some(card.id.clone());
    }
}

fn banner(rect: Rect, out: &mut Outcome) {
    let p = theme();
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        2.0,
        c(p.border),
    );
    let x = rect.x + 30.0;
    let cy = rect.y + rect.h / 2.0;
    draw_icon(Icon::Community, x + 14.0, cy, 28.0, c(p.text_muted));
    let tx = x + 28.0 + 18.0;
    let strong = TextStyle::BodyStrong.spec().line_height;
    let small = TextStyle::Small.spec().line_height;
    let top = cy - (strong + small) / 2.0;
    let props = ButtonProps {
        label: "Browse in Community \u{2192}",
        kind: ButtonKind::Link,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    };
    let bw = button_width(&props);
    let btn = Rect::new(
        rect.right() - 30.0 - bw,
        cy - ButtonSize::Small.height() / 2.0,
        bw,
        ButtonSize::Small.height(),
    );
    let tw = (btn.x - 16.0 - tx).max(0.0);
    draw_styled_ellipsized(BANNER_TITLE, tx, top, tw, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(
        BANNER_BODY,
        tx,
        top + strong,
        tw,
        TextStyle::Small,
        c(p.text_muted),
    );
    out.community |= press("browse-community", btn, &props);
}

// ---------------------------------------------------------------- no courses

fn no_courses(page: Rect, out: &mut Outcome) {
    let p = theme();
    let (card, buttons) = empty_layout(page);
    card_chrome(card);
    let inner = card.inset(PLAN_PAD);
    draw_styled(NO_COURSES_TITLE, inner.x, inner.y, TextStyle::H1, c(p.text));
    let mut y = inner.y + TextStyle::H1.spec().line_height + 12.0;
    for line in wrap_lines(NO_COURSES_BODY, TextStyle::Body, inner.w, None) {
        draw_styled(&line, inner.x, y, TextStyle::Body, c(p.text_muted));
        y += TextStyle::Body.spec().line_height;
    }
    let community = ButtonProps {
        label: "Open Community",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Large,
        ..ButtonProps::default()
    };
    let retry = ButtonProps {
        label: "Try again",
        kind: ButtonKind::Primary,
        ..community
    };
    out.community |= press("community", buttons[0], &community);
    out.reload |= press("retry", buttons[1], &retry);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::scene::learn::data::{LearnView, YourCourse};
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame, keys, press as press_at, release};

    pub(crate) fn plan_item(number: u8, id: &str) -> PlanItemView {
        let part = [
            PracticePart::WarmUp,
            PracticePart::Review,
            PracticePart::New,
        ][(number as usize - 1) % 3];
        PlanItemView {
            number,
            part,
            why: "a lesson you know, to loosen up".into(),
            title: format!("Lesson {id}"),
            meta: "Unit 1 \u{b7} Right hand \u{b7} 72 BPM".into(),
            best_stars: Some(2),
            minutes: crate::scene::learn::data::part_minutes(part),
            key: ("piano".into(), id.into()),
        }
    }

    fn named_item(number: u8, id: &str, title: &str) -> PlanItemView {
        PlanItemView {
            title: title.into(),
            ..plan_item(number, id)
        }
    }

    fn plan() -> TodayState {
        TodayState::Plan(vec![
            PlanItemView {
                why: "your shakiest skill: rhythm".into(),
                ..named_item(1, "a", "Steady beat")
            },
            PlanItemView {
                why: "due today, last played 4 days ago".into(),
                ..named_item(2, "b", "Mary Had a Little Lamb")
            },
            PlanItemView {
                why: "next in Piano from zero".into(),
                ..named_item(3, "c", "Rests and silence")
            },
        ])
    }

    fn card(id: &str, title: &str, tag: CourseTag, done: usize, shareable: bool) -> CourseCardView {
        CourseCardView {
            id: id.into(),
            title: title.into(),
            description: "A slow, friendly start: one hand, then two, then your first songs."
                .into(),
            tag,
            units: 4,
            lessons: 14,
            done,
            cta: if done == 0 { "Start" } else { "Continue" },
            next: "Next: Rests and silence".into(),
            shareable,
        }
    }

    fn four() -> Vec<CourseCardView> {
        let mut all = cards();
        all.push(card("extra", "Chords", CourseTag::Community, 0, false));
        all
    }

    fn cards() -> Vec<CourseCardView> {
        vec![
            card("piano", "Piano from zero", CourseTag::BuiltIn, 5, false),
            card(
                "scales",
                "Scales in every key",
                CourseTag::Community,
                0,
                false,
            ),
            card("mine", "My warm-ups", CourseTag::Yours, 0, true),
        ]
    }

    pub(crate) fn view_with(today: Option<TodayState>) -> LearnView {
        LearnView {
            today,
            weekday: 2,
            week: [
                WeekCell::Played,
                WeekCell::Missed,
                WeekCell::TodayOpen,
                WeekCell::Future,
                WeekCell::Future,
                WeekCell::Future,
                WeekCell::Future,
            ],
            streak: 3,
            cards: cards(),
            your: Some(YourCourse {
                card: 0,
                next_up: Some((
                    "Next up \u{b7} Unit 3 \u{b7} Rhythm basics".into(),
                    "Rests and silence".into(),
                )),
            }),
        }
    }

    fn empty_view() -> LearnView {
        LearnView {
            today: None,
            cards: vec![],
            your: None,
            streak: 0,
            ..view_with(None)
        }
    }

    fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 {
            size::SIDEBAR
        } else {
            size::SIDEBAR_RAIL
        };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    fn run(view: &LearnView, tab: usize, input: FrameInput, window: f32) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(view, tab, content(window)));
        out
    }

    fn click(view: &LearnView, tab: usize, r: Rect, window: f32) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        run(view, tab, press_at(x, y), window);
        let out = run(view, tab, release(x, y), window);
        crate::ui::kit::reset();
        out
    }

    #[test]
    fn today_has_a_row_per_step_inside_the_content() {
        for w in [1920.0, 1440.0] {
            let c = content(w);
            for n in 1..=3 {
                let today = TodayState::Plan((1..=n).map(|i| plan_item(i as u8, "x")).collect());
                let l = today_layout(c, &today, None);
                let parts = l.plan(n);
                assert_eq!(parts.rows.len(), n);
                for r in
                    parts
                        .rows
                        .iter()
                        .chain([&parts.start, &l.left, &l.right, &l.week, &l.course])
                {
                    assert!(
                        r.x >= c.x && r.right() <= c.right() + 0.01,
                        "{n} {w}: {r:?}"
                    );
                    assert!(
                        r.y >= c.y && r.bottom() <= c.y + l.height + 0.01,
                        "{n} {w}: {r:?}"
                    );
                }
                assert!(
                    parts.rows.last().unwrap().bottom() + PLAN_GAP <= parts.start.y + 0.01,
                    "rows clear the button"
                );
                assert!(parts.start.h >= size::HIT_MIN);
                assert!(l.week.bottom() + GRID_GAP <= l.course.y + 0.01);
                assert_eq!(l.rail, w < 1600.0);
            }
        }
    }

    /// At every text size the cards' text stays inside them and clear of its neighbours.
    #[test]
    fn learn_text_stays_inside_its_boxes_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut,
        };
        let mut problems = Vec::new();
        let mut done = view_with(Some(TodayState::Done { xp: 50, streak: 3 }));
        done.week[2] = WeekCell::TodayDone;
        let first = view_with(Some(TodayState::FirstLesson {
            key: ("piano".into(), "find-c".into()),
            title: "Find middle C".into(),
        }));
        let states = [
            ("plan", view_with(Some(plan()))),
            ("first lesson", first),
            ("done", done),
            ("no courses", empty_view()),
        ];
        for (state, view) in &states {
            for pct in [100, 115, 130] {
                for w in [1920.0, 1440.0] {
                    let c = content(w);
                    for tab in [TAB_TODAY, TAB_COURSES] {
                        let mut boxes = Vec::new();
                        let texts = drawn_at_scale(pct, || {
                            // The page scrolls when taller than the window, losing a gutter's width.
                            let next = next_text(view);
                            let today = view.today.as_ref().filter(|_| !view.cards.is_empty());
                            let height = match (tab, today) {
                                (_, None) => c.h,
                                (TAB_COURSES, _) => courses_layout(c, &view.cards).height,
                                (_, Some(t)) => today_layout(c, t, next.as_ref()).height,
                            };
                            let page = if height > c.h {
                                Rect::new(
                                    c.x,
                                    c.y,
                                    c.w - crate::ui::kit::containers::BAR_GUTTER,
                                    c.h,
                                )
                            } else {
                                c
                            };
                            match (tab, today) {
                                (_, None) => {}
                                (TAB_COURSES, _) => {
                                    boxes = courses_layout(page, &view.cards)
                                        .cards
                                        .into_iter()
                                        .map(|r| ("course card", r))
                                        .collect();
                                }
                                (_, Some(t)) => {
                                    let l = today_layout(page, t, next.as_ref());
                                    boxes = vec![
                                        ("plan", l.left),
                                        ("week", l.week),
                                        ("course", l.course),
                                    ];
                                    if matches!(t, TodayState::Plan(_)) {
                                        boxes.extend(
                                            l.plan(3).rows.into_iter().map(|r| ("step", r)),
                                        );
                                    }
                                }
                            }
                            draw(view, tab, c);
                        });
                        for p in texts_crossing(&texts, &boxes)
                            .into_iter()
                            .chain(texts_cut(&texts, &[]))
                        {
                            problems.push(format!("{state}, tab {tab} at {pct}% and {w}: {p}"));
                        }
                    }
                }
            }
        }
        assert_no_problems("Learn", problems);
    }

    #[test]
    fn the_columns_are_1_6_to_1_and_fill_the_window() {
        let l = today_layout(content(1920.0), &plan(), None);
        assert!(
            (l.left.w / l.right.w - 1.6).abs() < 0.01,
            "{} {}",
            l.left.w,
            l.right.w
        );
        assert!((l.right.x - l.left.right() - GRID_GAP).abs() < 0.01);
        assert!(l.height >= crate::gfx::VIRTUAL_H - 0.01);
        let rail = today_layout(content(1440.0), &plan(), None);
        assert!((rail.left.w - 736.0).abs() < 1.0, "{}", rail.left.w);
    }

    #[test]
    fn the_start_row_wraps_the_reward_at_the_rail_and_keeps_the_hint_when_wide() {
        let wide = today_layout(content(1920.0), &plan(), None);
        let b = bottom_row(
            wide.plan(3).start,
            wide.left.right() - PLAN_PAD,
            &reward_text(3),
        );
        assert_eq!(b.reward.len(), 1);
        assert!(b.hint_x.is_some());
        let rail = today_layout(content(1440.0), &plan(), None);
        let parts = rail.plan(3);
        let b = bottom_row(parts.start, rail.left.right() - PLAN_PAD, &reward_text(3));
        assert!(b.reward.len() <= 2);
        for line in &b.reward {
            assert!(
                b.reward_x + text_width(line, TextStyle::Small)
                    <= rail.left.right() - PLAN_PAD + 0.01
            );
        }
    }

    #[test]
    fn copy_follows_the_mockups() {
        assert_eq!(
            first_lesson_label("Find middle C"),
            "Start \u{201c}Find middle C\u{201d}"
        );
        assert_eq!(
            reward_text(3),
            "Finish all three for +50 XP and today's streak day."
        );
        assert_eq!(
            reward_text(2),
            "Finish both for +50 XP and today's streak day."
        );
        assert_eq!(
            reward_text(1),
            "Finish this step for +50 XP and today's streak day."
        );
        assert_eq!(DONE_TITLE, "Done for today");
        assert_eq!(done_line(50, 3), "+50 XP \u{b7} 3-day streak");
        assert_eq!(done_line(50, 0), "+50 XP");
        assert_eq!(done_line(0, 3), "3-day streak");
        assert_eq!(done_line(0, 0), "");
        assert_eq!(session_overline(2), "Wednesday \u{b7} today's session");
        assert_eq!(NO_COURSES_TITLE, "No courses yet");
        assert_eq!(size_label(&cards()[0]), "4 units \u{b7} 14 lessons");
        assert_eq!(progress_text(&cards()[0], false), "5 of 14");
        assert_eq!(progress_text(&cards()[1], false), "Not started");
        assert_eq!(days_in_a_row(1).as_deref(), Some("1 day in a row"));
        assert_eq!(days_in_a_row(0), None);
    }

    #[test]
    fn start_session_reports_start() {
        let v = view_with(Some(plan()));
        let l = today_layout(
            content(1920.0),
            v.today.as_ref().unwrap(),
            next_text(&v).as_ref(),
        );
        let out = click(&v, TAB_TODAY, l.plan(3).start, 1920.0);
        assert_eq!(
            out,
            Outcome {
                start: true,
                ..Outcome::default()
            }
        );
    }

    #[test]
    fn enter_starts_on_today_only() {
        let v = view_with(Some(plan()));
        crate::ui::kit::reset();
        assert!(run(&v, TAB_TODAY, keys(&[KeyCode::Enter]), 1920.0).start);
        crate::ui::kit::reset();
        assert!(!run(&v, TAB_COURSES, keys(&[KeyCode::Enter]), 1920.0).start);
        crate::ui::kit::reset();
        let done = view_with(Some(TodayState::Done { xp: 50, streak: 3 }));
        assert!(!run(&done, TAB_TODAY, keys(&[KeyCode::Enter]), 1920.0).start);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_first_lesson_button_starts_and_browse_opens_the_courses_tab() {
        let v = view_with(Some(TodayState::FirstLesson {
            key: ("piano".into(), "find-c".into()),
            title: "Find middle C".into(),
        }));
        let l = today_layout(
            content(1920.0),
            v.today.as_ref().unwrap(),
            next_text(&v).as_ref(),
        );
        assert!(first_button(l.left).h >= size::HIT_MIN && browse_rect(l.left).h >= size::HIT_MIN);
        assert!(browse_rect(l.left).y >= first_button(l.left).bottom());
        assert!(click(&v, TAB_TODAY, first_button(l.left), 1920.0).start);
        assert_eq!(
            click(&v, TAB_TODAY, browse_rect(l.left), 1920.0).tab,
            Some(TAB_COURSES)
        );
    }

    #[test]
    fn the_done_card_offers_more_practice_and_the_library() {
        let v = view_with(Some(TodayState::Done { xp: 50, streak: 3 }));
        let l = today_layout(
            content(1920.0),
            v.today.as_ref().unwrap(),
            next_text(&v).as_ref(),
        );
        let [more, library] = [button_row(l.left, 2)[0], button_row(l.left, 2)[1]];
        assert!(more.h >= size::HIT_MIN && (more.w - library.w).abs() < 0.01);
        assert_eq!(click(&v, TAB_TODAY, more, 1920.0).tab, Some(TAB_COURSES));
        assert!(click(&v, TAB_TODAY, library, 1920.0).library);
    }

    #[test]
    fn your_course_opens_the_course_and_all_courses_the_tab() {
        let v = view_with(Some(plan()));
        let l = today_layout(
            content(1920.0),
            v.today.as_ref().unwrap(),
            next_text(&v).as_ref(),
        );
        let inner = l.course.inset(SIDE_PAD);
        let row_y = inner.y
            + SIDE_HEAD_H
            + SIDE_GAP
            + COURSE_BAND_H
            + SIDE_GAP
            + 32.0
            + CARD_GAP
            + BAR_ROW_H
            + SIDE_GAP;
        let open = Rect::new(inner.right() - 60.0, row_y + 20.0, 40.0, 40.0);
        assert_eq!(
            click(&v, TAB_TODAY, open, 1920.0).open_course.as_deref(),
            Some("piano")
        );
        let all = Rect::new(inner.right() - 30.0, inner.y, 30.0, SIDE_HEAD_H);
        assert_eq!(click(&v, TAB_TODAY, all, 1920.0).tab, Some(TAB_COURSES));
    }

    #[test]
    fn the_tabs_report_the_other_tab() {
        let v = view_with(Some(plan()));
        let tabs = tabs_rect(content(1920.0));
        assert!(tabs.h >= size::HIT_MIN);
        let courses = Rect::new(tabs.right() - 40.0, tabs.y, 30.0, tabs.h);
        assert_eq!(click(&v, TAB_TODAY, courses, 1920.0).tab, Some(TAB_COURSES));
        let today = Rect::new(tabs.x + 10.0, tabs.y, 30.0, tabs.h);
        assert_eq!(click(&v, TAB_COURSES, today, 1920.0).tab, Some(TAB_TODAY));
    }

    #[test]
    fn the_courses_tab_has_a_card_per_course_in_three_columns() {
        for w in [1920.0, 1440.0] {
            let c = content(w);
            let l = courses_layout(c, &four());
            assert_eq!(l.cards.len(), 4);
            assert_eq!(l.cards[0].y, l.cards[2].y);
            assert!(l.cards[3].y > l.cards[0].bottom());
            assert_eq!(l.stacked, w < 1600.0);
            for r in l.cards.iter().chain([&l.banner]) {
                assert!(r.x >= c.x && r.right() <= c.right() + 0.01, "{r:?}");
            }
            assert!(l.banner.y >= l.cards[3].bottom());
            for (card, rect) in cards().iter().zip(courses_layout(c, &cards()).cards) {
                let p = card_parts(rect, card, &l.metrics);
                for b in [p.cta, p.share.unwrap_or(p.cta)] {
                    assert!(b.h >= size::HIT_MIN, "{b:?}");
                    assert!(
                        b.x >= rect.x && b.right() <= rect.right() && b.bottom() <= rect.bottom()
                    );
                }
                assert!(p.next.w > 40.0, "{} {:?}", w, p.next);
                assert!(p.next.right() <= rect.right() && p.hit.bottom() <= p.cta.y);
            }
        }
    }

    #[test]
    fn a_card_click_and_its_button_open_the_course_and_share_is_only_on_shareable_ones() {
        let v = view_with(Some(plan()));
        let l = courses_layout(content(1920.0), &cards());
        let parts: Vec<CardParts> = cards()
            .iter()
            .zip(&l.cards)
            .map(|(c, r)| card_parts(*r, c, &l.metrics))
            .collect();
        assert!(parts[0].share.is_none() && parts[1].share.is_none());
        assert!(parts[2].share.is_some());
        assert_eq!(
            click(&v, TAB_COURSES, parts[1].hit, 1920.0)
                .open_course
                .as_deref(),
            Some("scales")
        );
        assert_eq!(
            click(&v, TAB_COURSES, parts[0].cta, 1920.0)
                .open_course
                .as_deref(),
            Some("piano")
        );
        let out = click(&v, TAB_COURSES, parts[2].share.unwrap(), 1920.0);
        assert_eq!(
            out,
            Outcome {
                share: Some("mine".into()),
                ..Outcome::default()
            }
        );
    }

    #[test]
    fn only_the_card_in_progress_is_primary() {
        assert_eq!(primary_card(&cards()), Some(0));
        assert_eq!(primary_card(&cards()[1..]), None);
    }

    #[test]
    fn the_banner_opens_community() {
        let v = view_with(Some(plan()));
        let l = courses_layout(content(1920.0), &cards());
        let r = Rect::new(l.banner.right() - 60.0, l.banner.y + 30.0, 30.0, 44.0);
        assert!(click(&v, TAB_COURSES, r, 1920.0).community);
    }

    #[test]
    fn no_courses_reads_so_and_try_again_reloads() {
        let v = empty_view();
        for w in [1920.0, 1440.0] {
            let (card, buttons) = empty_layout(content(w));
            assert!(card.bottom() < crate::gfx::VIRTUAL_H);
            assert!(
                buttons
                    .iter()
                    .all(|b| b.h >= size::HIT_MIN && b.y >= card.y && b.bottom() <= card.bottom())
            );
        }
        let (_, buttons) = empty_layout(content(1920.0));
        for tab in [TAB_TODAY, TAB_COURSES] {
            assert!(click(&v, tab, buttons[1], 1920.0).reload);
            assert!(click(&v, tab, buttons[0], 1920.0).community);
        }
    }

    fn draw_headless(view: &LearnView, tab: usize, kind: ThemeKind, window: f32) -> usize {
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
                    draw(view, tab, content(window));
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
    fn learn_draws_in_every_theme_at_both_widths() {
        let first = TodayState::FirstLesson {
            key: ("piano".into(), "a".into()),
            title: "Find middle C".into(),
        };
        let done = TodayState::Done { xp: 50, streak: 3 };
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for today in [plan(), first.clone(), done.clone()] {
                    assert!(
                        draw_headless(&view_with(Some(today)), TAB_TODAY, kind, w) > 60,
                        "today {kind:?} {w}"
                    );
                }
                assert!(
                    draw_headless(&view_with(Some(plan())), TAB_COURSES, kind, w) > 60,
                    "courses {kind:?} {w}"
                );
                assert!(
                    draw_headless(&empty_view(), TAB_TODAY, kind, w) > 10,
                    "empty {kind:?} {w}"
                );
                assert!(
                    draw_headless(&empty_view(), TAB_COURSES, kind, w) > 10,
                    "empty {kind:?} {w}"
                );
            }
        }
    }

    fn render_png(view: &LearnView, tab: usize, kind: ThemeKind, window: f32) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let shell = crate::ui::shell::shell_layout(window);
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
                        crate::ui::shell::SidebarItem::Learn,
                        &device,
                        &Default::default(),
                    );
                    draw(view, tab, shell.content);
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::kit::reset();
        image
    }

    /// `LEARN_PNG_DIR=/some/dir cargo test -p neothesia write_learn_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_learn_pngs() {
        let out = std::env::var_os("LEARN_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set LEARN_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let today = view_with(Some(plan()));
        for (kind, name) in [
            (ThemeKind::Dark, "learn-today-dark.png"),
            (ThemeKind::Light, "learn-today-light.png"),
            (ThemeKind::HighContrast, "learn-today-high_contrast.png"),
        ] {
            render_png(&today, TAB_TODAY, kind, 1920.0)
                .save(out.join(name))
                .unwrap();
        }
        let first = view_with(Some(TodayState::FirstLesson {
            key: ("piano".into(), "find-c".into()),
            title: "Find middle C".into(),
        }));
        render_png(&first, TAB_TODAY, ThemeKind::Dark, 1920.0)
            .save(out.join("learn-today-new-dark.png"))
            .unwrap();
        let mut done = view_with(Some(TodayState::Done { xp: 50, streak: 3 }));
        done.week[2] = WeekCell::TodayDone;
        render_png(&done, TAB_TODAY, ThemeKind::Light, 1920.0)
            .save(out.join("learn-today-done-light.png"))
            .unwrap();
        render_png(&today, TAB_COURSES, ThemeKind::Light, 1920.0)
            .save(out.join("learn-courses-light.png"))
            .unwrap();
        render_png(&today, TAB_TODAY, ThemeKind::Light, 1440.0)
            .save(out.join("learn-today-rail-light.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let today = view_with(Some(plan()));
        vec![
            (
                "learn-today-130-light.png",
                render_png(&today, TAB_TODAY, ThemeKind::Light, 1920.0),
            ),
            (
                "learn-today-130-rail-light.png",
                render_png(&today, TAB_TODAY, ThemeKind::Light, 1440.0),
            ),
            (
                "learn-courses-130-light.png",
                render_png(&today, TAB_COURSES, ThemeKind::Light, 1920.0),
            ),
        ]
    }
}
