//! The dev-only Kit gallery: every component in every state, on the active theme. Each
//! component task adds its sections to the page it belongs to.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::button::{
    ButtonKind, ButtonProps, ButtonSize, button_width, paint_button, paint_icon_button_static,
    paint_play_button_static,
};
use super::icon::Icon;
use super::interact::Visual;
use crate::gfx::{draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, text_width};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GalleryPage {
    Controls,
    Display,
    Media,
    Overlays,
}

impl GalleryPage {
    pub const ALL: [GalleryPage; 4] = [
        GalleryPage::Controls,
        GalleryPage::Display,
        GalleryPage::Media,
        GalleryPage::Overlays,
    ];

    pub fn id(self) -> &'static str {
        match self {
            GalleryPage::Controls => "controls",
            GalleryPage::Display => "display",
            GalleryPage::Media => "media",
            GalleryPage::Overlays => "overlays",
        }
    }

    fn title(self) -> &'static str {
        match self {
            GalleryPage::Controls => "Kit: controls",
            GalleryPage::Display => "Kit: display",
            GalleryPage::Media => "Kit: media",
            GalleryPage::Overlays => "Kit: overlays and navigation",
        }
    }

    /// Section titles, laid out two per row. Component tasks fill them in.
    fn sections(self) -> &'static [&'static str] {
        match self {
            GalleryPage::Controls => &["Buttons", "Toggles", "Text fields", "Selection"],
            GalleryPage::Display => &[
                "Cards and rows",
                "Chips and badges",
                "Avatars and stars",
                "Progress",
            ],
            GalleryPage::Media => &["Cover cards", "Generated covers"],
            GalleryPage::Overlays => &["Dialogs", "Menus and tooltips", "Toasts", "Navigation"],
        }
    }
}

const HINT: &str = "PgUp / PgDn page    T theme    Esc back";
const TITLE_H: f32 = 72.0;
const SECTION_H: f32 = 450.0;

/// A surface card with an overline title; returns the area inside the padding below it.
pub fn section(title: &str, rect: Rect) -> Rect {
    let p = theme();
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD, c(p.surface));
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        1.0,
        c(p.border),
    );
    let inner = rect.inset(space::CARD_PAD);
    draw_styled(
        title,
        inner.x,
        inner.y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    inner.split_top(20.0 + space::S16).1
}

/// The inner rect of section `index` of `page`, for the component tasks to draw into.
fn section_rects(page: GalleryPage, area: Rect) -> Vec<Rect> {
    let body = Rect::new(
        area.x + space::PAGE_X,
        area.y + space::PAGE_TOP + TITLE_H,
        area.w - 2.0 * space::PAGE_X,
        area.h - space::PAGE_TOP - TITLE_H - space::S40,
    );
    body.grid(
        2,
        SECTION_H,
        space::CARD_GAP,
        space::CARD_GAP,
        page.sections().len(),
    )
}

/// Draw `page` into `area` (virtual px).
pub fn draw_gallery(page: GalleryPage, area: Rect) {
    let p = theme();
    draw_rounded_rectangle(area.x, area.y, area.w, area.h, 0.0, c(p.bg));
    let x = area.x + space::PAGE_X;
    let y = area.y + space::PAGE_TOP;
    draw_styled(page.title(), x, y, TextStyle::H1, c(p.text));
    let hint_w = crate::gfx::text_width(HINT, TextStyle::Caption);
    draw_styled(
        HINT,
        area.right() - space::PAGE_X - hint_w,
        y + 8.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
    for (rect, title) in section_rects(page, area).into_iter().zip(page.sections()) {
        let body = section(title, rect);
        if page == GalleryPage::Controls && *title == "Buttons" {
            buttons_section(body);
        }
    }
}

/// The Buttons section: kinds by states, then sizes, an icon-only row and a play button.
fn buttons_section(body: Rect) {
    const STATES: [&str; 6] = [
        "Default", "Hover", "Pressed", "Focused", "Disabled", "Loading",
    ];
    const KINDS: [(&str, &str, ButtonKind); 4] = [
        ("Primary", "Play", ButtonKind::Primary),
        ("Secondary", "Save", ButtonKind::Secondary),
        ("Ghost", "Open", ButtonKind::Ghost),
        ("Danger", "Delete", ButtonKind::Danger),
    ];
    let p = theme();
    let label_w = 120.0;
    let gap = 12.0;
    let col_w = (body.w - label_w - 6.0 * gap) / 6.0;
    let col_x = |i: usize| body.x + label_w + gap + i as f32 * (col_w + gap);
    for (i, name) in STATES.iter().enumerate() {
        let w = text_width(name, TextStyle::Caption);
        draw_styled(
            name,
            col_x(i) + (col_w - w) / 2.0,
            body.y,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    let mut y = body.y + 28.0;
    for (name, text, kind) in KINDS {
        draw_styled(name, body.x, y + 12.0, TextStyle::Small, c(p.text_muted));
        for i in 0..STATES.len() {
            let visual = Visual {
                hover: if i == 1 || i == 2 { 1.0 } else { 0.0 },
                pressed: i == 2,
                focused: i == 3,
                disabled: i == 4,
                selected: false,
            };
            let props = ButtonProps {
                label: if i == 5 { "Go" } else { text },
                kind,
                loading: i == 5,
                ..ButtonProps::default()
            };
            paint_button(Rect::new(col_x(i), y, col_w, 48.0), visual, &props);
        }
        y += 48.0 + 8.0;
    }
    y += 4.0;
    draw_rounded_rectangle(body.x, y, body.w, 1.0, 0.0, c(p.border));
    y += 12.0;
    draw_styled(
        "Sizes, icons, loading",
        body.x,
        y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    y += 28.0;
    let mut x = body.x;
    let idle = Visual::default();
    let sized = [
        (
            "Start \u{b7} 56",
            ButtonSize::Large,
            Some(Icon::Play),
            false,
        ),
        ("Resume \u{b7} 48", ButtonSize::Medium, None, false),
        ("Retry \u{b7} 44", ButtonSize::Small, None, false),
        ("Saving\u{2026}", ButtonSize::Medium, None, true),
    ];
    for (label, size, icon, loading) in sized {
        let props = ButtonProps {
            label,
            size,
            icon,
            loading,
            ..ButtonProps::default()
        };
        let w = button_width(&props);
        let h = size.height();
        paint_button(Rect::new(x, y + (56.0 - h) / 2.0, w, h), idle, &props);
        x += w + 16.0;
    }
    paint_icon_button_static(
        Rect::new(x, y + 4.0, 48.0, 48.0),
        idle,
        Icon::Settings,
        ButtonKind::Secondary,
    );
    x += 48.0 + 16.0;
    paint_icon_button_static(
        Rect::new(x, y + 4.0, 48.0, 48.0),
        idle,
        Icon::Close,
        ButtonKind::Ghost,
    );
    x += 48.0 + 16.0;
    paint_play_button_static(Rect::new(x, y, 56.0, 56.0), idle);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_ids_and_sections_fit_the_canvas() {
        let ids: Vec<_> = GalleryPage::ALL.iter().map(|p| p.id()).collect();
        assert_eq!(ids, ["controls", "display", "media", "overlays"]);
        let area = Rect::new(0.0, 0.0, crate::gfx::VIRTUAL_W, crate::gfx::VIRTUAL_H);
        for page in GalleryPage::ALL {
            for r in section_rects(page, area) {
                assert!(
                    r.bottom() <= area.bottom() && r.right() <= area.right(),
                    "{page:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod snapshot {
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use neothesia_core::design::studio::ThemeKind;

    /// Writes `design/studio-stage/0b/gallery-<page>-<theme>.png` through an offscreen wgpu
    /// render. Ignored by default (needs a GPU or software Vulkan adapter); see
    /// docs/superpowers/notes/2026-12-20-screenshot-harness.md.
    #[test]
    #[ignore = "needs a GPU or software GL adapter; writes PNGs, see docs/superpowers/notes/2026-12-20-screenshot-harness.md"]
    fn write_kit_gallery_pngs() {
        let out =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/0b");
        std::fs::create_dir_all(&out).unwrap();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for page in GalleryPage::ALL {
                kit::reset();
                let image = crate::ui::theme::with_theme(kind, || {
                    let mut harness = egui_kittest::Harness::builder()
                        .with_size(egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H))
                        .with_pixels_per_point(1.0)
                        .wgpu()
                        .build_ui(|ui| {
                            let ctx = ui.ctx().clone();
                            ctx.set_fonts(gfx::font_definitions());
                            gfx::begin_frame(&ctx);
                            gfx::set_virtual_camera();
                            kit::begin_frame_with(FrameInput::default());
                            draw_gallery(page, Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H));
                            kit::end_frame();
                            gfx::end_frame();
                        });
                    harness.run();
                    harness.render().expect("offscreen render")
                });
                image
                    .save(out.join(format!("gallery-{}-{}.png", page.id(), kind.id())))
                    .unwrap();
            }
        }
    }
}
