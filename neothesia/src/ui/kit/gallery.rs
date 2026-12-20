//! The dev-only Kit gallery: every component in every state, on the active theme. Each
//! component task adds its sections to the page it belongs to.

use neothesia_core::design::studio::{radius, space, TextStyle};

use crate::gfx::{draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled};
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
const SECTION_H: f32 = 400.0;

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
        let _body = section(title, rect);
    }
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
