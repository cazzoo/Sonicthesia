//! The media card: a cover image (or generated cover), a title, subtitle, meta chips and a
//! trailing text, with an optional progress bar.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::button::{lerp, with_alpha};
use super::display::{CHIP_H, ChipTone, card_shadow, chip, chip_width, skeleton_alpha};
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::images::{CoverState, paint_generated_cover_corners};
use super::input;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    WHITE, draw_circle, draw_image_cover_corners, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_shadow, draw_styled, draw_styled_ellipsized, ellipsize,
    pop_clip, push_clip, text_width, wrap_whole,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};

pub struct MediaCardProps<'a> {
    /// The cover state from `ImageCache::request`; `None` shows the generated cover.
    pub cover: Option<&'a CoverState>,
    /// Seeds the generated cover (usually the title).
    pub seed: &'a str,
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub meta: &'a [(&'a str, ChipTone)],
    /// Right-aligned text on the chip row (a duration, say).
    pub trailing: Option<&'a str>,
    /// A star before `trailing` (a best score).
    pub trailing_star: bool,
    /// A small label pill on the cover's top right ("New").
    pub badge: Option<&'a str>,
    /// Show the round play button over the cover while hovered.
    pub hover_play: bool,
    /// 0..=1: a 4 px bar at the very bottom.
    pub progress: Option<f32>,
    /// Image width / height.
    pub aspect: f32,
}

impl Default for MediaCardProps<'_> {
    fn default() -> Self {
        Self {
            cover: None,
            seed: "",
            title: "",
            subtitle: None,
            meta: &[],
            trailing: None,
            trailing_star: false,
            badge: None,
            hover_play: false,
            progress: None,
            aspect: 16.0 / 10.0,
        }
    }
}

pub const PROGRESS_H: f32 = 4.0;
const HOVER_LIFT: f32 = 2.0;
const PAD: f32 = space::S16;
const CHIP_GAP: f32 = space::S8;

fn image_height(w: f32, props: &MediaCardProps) -> f32 {
    w / props.aspect.max(0.1)
}

fn has_meta_row(props: &MediaCardProps) -> bool {
    !props.meta.is_empty() || props.trailing.is_some()
}

/// The title on one line, or on two when it does not fit one but fits both whole; a title that
/// fits neither is ellipsized on one.
fn title_lines(w: f32, props: &MediaCardProps) -> Vec<String> {
    let inner_w = (w - 2.0 * PAD).max(0.0);
    if text_width(props.title, TextStyle::BodyStrong) <= inner_w {
        return vec![props.title.to_string()];
    }
    wrap_whole(props.title, TextStyle::BodyStrong, inner_w, 2).unwrap_or_else(|| {
        vec![ellipsize(props.title, TextStyle::BodyStrong, inner_w).into_owned()]
    })
}

/// The card height for a card `w` wide: the image, then the text rows `props` has.
pub fn media_card_height(w: f32, props: &MediaCardProps) -> f32 {
    let mut h = image_height(w, props)
        + PAD
        + title_lines(w, props).len() as f32 * TextStyle::BodyStrong.spec().line_height;
    if props.subtitle.is_some() {
        h += space::S4 + TextStyle::Small.spec().line_height;
    }
    if has_meta_row(props) {
        h += space::S12 + CHIP_H;
    }
    h += PAD;
    if props.progress.is_some() {
        h += PROGRESS_H;
    }
    h
}

/// How many of `props.meta` fit in `avail` px, in order; later chips are dropped first.
pub fn visible_meta(props: &MediaCardProps, avail: f32) -> usize {
    let mut used = 0.0;
    for (i, (label, _)) in props.meta.iter().enumerate() {
        let w = chip_width(label, false) + if i > 0 { CHIP_GAP } else { 0.0 };
        if used + w > avail {
            return i;
        }
        used += w;
    }
    props.meta.len()
}

/// The cover in the card's top rounded corners.
fn paint_cover(img: Rect, props: &MediaCardProps) {
    let top = [radius::CARD, radius::CARD, 0.0, 0.0];
    match props.cover {
        Some(CoverState::Ready(handle)) => {
            draw_image_cover_corners(handle, img.x, img.y, img.w, img.h, top, WHITE);
        }
        Some(CoverState::Loading) => {
            paint_generated_cover_corners(img, top, props.seed);
            // The skeleton pulse: the surface washes over the cover as the alpha dips.
            let wash = (1.0 - skeleton_alpha(input::now())).clamp(0.0, 1.0);
            draw_rounded_rectangle_corners(
                img.x,
                img.y,
                img.w,
                img.h,
                top,
                with_alpha(c(theme().surface_hover), wash),
            );
        }
        Some(CoverState::Missing) | None => paint_generated_cover_corners(img, top, props.seed),
    }
}

/// The badge and the hover play button on the cover.
fn paint_cover_overlays(img: Rect, hover: f32, props: &MediaCardProps) {
    let p = theme();
    if let Some(text) = props.badge {
        let w = text_width(text, TextStyle::Caption) + 2.0 * space::S12;
        let h = 28.0;
        let (x, y) = (img.right() - space::S12 - w, img.y + space::S12);
        draw_rounded_rectangle(x, y, w, h, radius::CHIP, with_alpha(c(p.bg), 0.72));
        draw_styled(
            text,
            x + space::S12,
            y + (h - TextStyle::Caption.spec().line_height) / 2.0,
            TextStyle::Caption,
            c(p.text),
        );
    }
    if props.hover_play && hover > 0.01 {
        let (cx, cy, d) = (img.x + img.w / 2.0, img.y + img.h / 2.0, 64.0);
        draw_circle(cx, cy, d / 2.0, with_alpha(c(p.accent), hover));
        draw_icon(
            Icon::Play,
            cx + d * 0.04,
            cy,
            d * 0.4,
            with_alpha(c(p.on_accent), hover),
        );
    }
}

/// The card in a given visual state: hover lifts it 2 px and swaps `surface` for
/// `surface_hover`.
pub fn paint_media_card(rect: Rect, visual: Visual, props: &MediaCardProps) {
    let p = theme();
    let hover = visual.hover.clamp(0.0, 1.0);
    let rect = Rect::new(rect.x, rect.y - HOVER_LIFT * hover, rect.w, rect.h);
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::CARD, s);
    }
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        lerp(c(p.surface), c(p.surface_hover), hover),
    );
    let img = Rect::new(
        rect.x,
        rect.y,
        rect.w,
        image_height(rect.w, props).min(rect.h),
    );
    paint_cover(img, props);
    paint_cover_overlays(img, hover, props);

    let inner_x = rect.x + PAD;
    let inner_w = (rect.w - 2.0 * PAD).max(0.0);
    let mut y = img.bottom() + PAD;
    for line in title_lines(rect.w, props) {
        draw_styled(&line, inner_x, y, TextStyle::BodyStrong, c(p.text));
        y += TextStyle::BodyStrong.spec().line_height;
    }
    if let Some(sub) = props.subtitle {
        y += space::S4;
        draw_styled_ellipsized(sub, inner_x, y, inner_w, TextStyle::Small, c(p.text_muted));
        y += TextStyle::Small.spec().line_height;
    }
    if has_meta_row(props) {
        y += space::S12;
        let trailing_w = props
            .trailing
            .map_or(0.0, |t| text_width(t, TextStyle::Small).min(inner_w / 2.0));
        let gap = if trailing_w > 0.0 { CHIP_GAP } else { 0.0 };
        // The star sits left of the trailing text: its room is not the chips'.
        let star_w = if props.trailing_star && trailing_w > 0.0 {
            space::S4 + 16.0
        } else {
            0.0
        };
        let n = visible_meta(props, (inner_w - trailing_w - star_w - gap).max(0.0));
        let mut x = inner_x;
        for (label, tone) in &props.meta[..n] {
            x += chip((x, y), label, *tone, false).w + CHIP_GAP;
        }
        if let Some(t) = props.trailing {
            let line = TextStyle::Small.spec().line_height;
            if props.trailing_star {
                draw_icon(
                    Icon::Star,
                    inner_x + inner_w - trailing_w - space::S4 - 8.0,
                    y + CHIP_H / 2.0,
                    16.0,
                    c(p.accent_text),
                );
            }
            draw_styled_ellipsized(
                t,
                inner_x + inner_w - trailing_w,
                y + (CHIP_H - line) / 2.0,
                trailing_w,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
    }
    if let Some(v) = props.progress {
        let strip = Rect::new(rect.x, rect.bottom() - PROGRESS_H, rect.w, PROGRESS_H);
        // The card's own rounded shape, cut down to the strip, so the bottom corners match.
        push_clip(strip.x, strip.y, strip.w, strip.h);
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD, c(p.track));
        pop_clip();
        let w = strip.w * v.clamp(0.0, 1.0);
        if w > 0.0 {
            push_clip(strip.x, strip.y, w, strip.h);
            draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD, c(p.accent));
            pop_clip();
        }
    }
    if visual.focused {
        paint_focus_ring(rect, radius::CARD, c(p.bg));
    }
}

/// An interactive media card.
pub fn media_card(id: WidgetId, rect: Rect, props: &MediaCardProps) -> Response {
    let res = interact(id, rect, true, true);
    paint_media_card(rect, res.visual, props);
    res
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    const META: [(&str, ChipTone); 3] = [
        ("Easy", ChipTone::Success),
        ("Piano", ChipTone::Neutral),
        ("A very long meta label that cannot fit", ChipTone::Info),
    ];

    #[test]
    fn height_grows_with_the_rows_present() {
        let bare = MediaCardProps {
            title: "Clair de Lune",
            ..Default::default()
        };
        let full = MediaCardProps {
            subtitle: Some("Debussy"),
            meta: &META,
            progress: Some(0.5),
            ..bare_clone(&bare)
        };
        let image_h = 400.0 / (16.0 / 10.0);
        let h_bare = media_card_height(400.0, &bare);
        let h_full = media_card_height(400.0, &full);
        assert!(h_bare > image_h);
        assert!(h_full > h_bare + CHIP_H);
    }

    fn bare_clone<'a>(p: &MediaCardProps<'a>) -> MediaCardProps<'a> {
        MediaCardProps {
            title: p.title,
            ..Default::default()
        }
    }

    #[test]
    fn meta_chips_that_do_not_fit_are_dropped_from_the_end() {
        let props = MediaCardProps {
            meta: &META,
            ..Default::default()
        };
        let two = chip_width("Easy", false) + CHIP_GAP + chip_width("Piano", false);
        assert_eq!(visible_meta(&props, 1000.0), 3);
        assert_eq!(visible_meta(&props, two + 1.0), 2);
        assert_eq!(visible_meta(&props, chip_width("Easy", false)), 1);
        assert_eq!(visible_meta(&props, 10.0), 0);
    }

    /// At 130 % text the chips drop before they reach the best-score star.
    #[test]
    fn chips_stop_short_of_the_trailing_star_at_large_text() {
        let meta = [("Medium", ChipTone::Warning), ("3:10", ChipTone::Neutral)];
        let props = MediaCardProps {
            title: "Gymnop\u{e9}die No. 1",
            subtitle: Some("Erik Satie"),
            meta: &meta,
            trailing: Some("91%"),
            trailing_star: true,
            ..Default::default()
        };
        let rect = Rect::new(0.0, 0.0, 280.0, 340.0);
        let texts = drawn_at_scale(130, || paint_media_card(rect, Visual::default(), &props));
        let trailing = texts
            .iter()
            .find(|t| t.text == "91%")
            .expect("the score is drawn");
        let star_left = trailing.x - space::S4 - 16.0;
        for (label, _) in &meta {
            if let Some(t) = texts.iter().find(|t| t.text == *label) {
                let chip_right = t.x + t.w + (chip_width(label, false) - t.w) / 2.0;
                assert!(
                    chip_right <= star_left + 0.5,
                    "{label} chip ends at {chip_right}, the star starts at {star_left}"
                );
            }
        }
    }

    #[test]
    fn a_card_inside_a_clip_leaves_it_unchanged_and_stays_within_it() {
        use crate::gfx;
        let outer = Rect::new(0.0, 0.0, 300.0, 200.0);
        let props = MediaCardProps {
            title: "Clair de Lune",
            subtitle: Some("Debussy"),
            meta: &META,
            trailing: Some("4:52"),
            progress: Some(0.5),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1920.0, 1080.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            gfx::begin_frame(ui.ctx());
            gfx::set_virtual_camera(crate::gfx::VIRTUAL_W);
            gfx::push_clip(outer.x, outer.y, outer.w, outer.h);
            paint_media_card(
                Rect::new(20.0, 20.0, 400.0, 360.0),
                Visual::default(),
                &props,
            );
            // Anything drawn now must still be inside the outer clip.
            gfx::draw_rectangle(0.0, 0.0, 2000.0, 2000.0, WHITE);
            gfx::pop_clip();
            gfx::end_frame();
        });
        out.textures_delta.clear();
        let outer_e = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(300.0, 200.0));
        assert!(out.shapes.len() > 5);
        for s in &out.shapes {
            // A fully clipped-out strip has an empty (inverted) rect, which draws nothing.
            let empty = s.clip_rect.width() <= 0.0 || s.clip_rect.height() <= 0.0;
            assert!(
                empty || outer_e.contains_rect(s.clip_rect),
                "{:?}",
                s.clip_rect
            );
        }
    }

    #[test]
    fn clicking_the_card_reports_a_click() {
        let rect = Rect::new(100.0, 100.0, 400.0, 360.0);
        let props = MediaCardProps {
            title: "The Entertainer",
            ..Default::default()
        };
        let id = WidgetId::new("card");
        let mut clicked = false;
        frame(at(150.0, 150.0), || {
            media_card(id, rect, &props);
        });
        frame(press(150.0, 150.0), || {
            media_card(id, rect, &props);
        });
        frame(release(150.0, 150.0), || {
            clicked = media_card(id, rect, &props).clicked
        });
        assert!(clicked);
    }
}
