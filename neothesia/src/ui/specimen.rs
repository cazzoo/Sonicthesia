//! Dev-only type and colour specimen, drawn on the current theme. Not reachable from
//! navigation; the ignored snapshot test below draws it to PNGs (see
//! docs/superpowers/notes/2026-12-20-screenshot-harness.md).

use neothesia_core::design::studio::{NOTE_PALETTE, Palette, TextStyle, radius, space};

use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_styled_ellipsized,
    draw_wrapped, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const STYLES: [(TextStyle, &str, &str); 9] = [
    (TextStyle::Display, "Display", "Aa Sonicthesia"),
    (TextStyle::H1, "H1", "Song library"),
    (TextStyle::H2, "H2", "Continue where you left off"),
    (TextStyle::H3, "H3", "Fur Elise, Beethoven"),
    (
        TextStyle::Body,
        "Body",
        "Play along with the falling notes.",
    ),
    (TextStyle::BodyStrong, "BodyStrong", "Start lesson 3 of 12"),
    (TextStyle::Small, "Small", "Last played yesterday at 18:40"),
    (TextStyle::Caption, "Caption", "Accuracy 92 percent"),
    (TextStyle::Overline, "Overline", "Practice today"),
];

const BOX_W: f32 = 360.0;
const LONG_TITLE: &str = "Nocturne in E-flat major, Op. 9 No. 2 (arranged for beginners)";
const PARAGRAPH: &str = "Hold each note until the bar reaches the line. Pressing early or late \
    lowers your timing score, so listen to the beat first and then join in.";
const PATH: &str = "/home/player/Music/Classical/Chopin/Nocturnes/nocturne_op9_no2_final_v3.mid";
const GLYPHS: &str = "\u{2605} Caf\u{e9} Fur Elise \u{266a} \u{2192}";

/// Draw the whole specimen into `area` (virtual px).
pub fn draw_specimen(area: Rect) {
    let p = theme();
    draw_rounded_rectangle(area.x, area.y, area.w, area.h, 0.0, c(p.bg));
    let page = Rect::new(
        area.x + space::PAGE_X,
        area.y + space::PAGE_TOP,
        area.w - 2.0 * space::PAGE_X,
        area.h - space::PAGE_TOP - space::S40,
    );
    let cols = page.columns(&[1.0, 1.0], space::CARD_GAP);
    draw_type_card(cols[0], p);

    let (palette, rest) = cols[1].split_top(396.0);
    let (_, rest) = rest.split_top(space::CARD_GAP);
    let (notes, rest) = rest.split_top(148.0);
    let (_, text_box) = rest.split_top(space::CARD_GAP);
    draw_palette_card(palette, p);
    draw_notes_card(notes, p);
    draw_fit_card(text_box, p);
}

/// A surface card with an overline title; returns the area inside the padding below the title.
fn card(r: Rect, title: &str, p: &Palette) -> Rect {
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(p.surface));
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD, 1.0, c(p.border));
    let inner = r.inset(space::CARD_PAD);
    draw_styled(
        title,
        inner.x,
        inner.y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    let (_, body) = inner.split_top(20.0 + space::S16);
    body
}

fn draw_type_card(r: Rect, p: &Palette) {
    let body = card(r, "Type", p);
    let mut y = body.y;
    for (style, name, sample) in STYLES {
        let spec = style.spec();
        draw_styled(sample, body.x, y, style, c(p.text));
        let label = format!("{name}  {}px / {}", spec.size, spec.weight);
        let w = text_width(&label, TextStyle::Caption);
        let caption = TextStyle::Caption.spec();
        let label_top = y + spec.line_height - caption.line_height;
        draw_styled(
            &label,
            body.right() - w,
            label_top,
            TextStyle::Caption,
            c(p.text_muted),
        );
        y += spec.line_height + space::S20;
    }
}

fn draw_palette_card(r: Rect, p: &Palette) {
    let body = card(r, "Palette", p);
    let tokens = [
        ("bg", p.bg),
        ("sidebar", p.sidebar),
        ("surface", p.surface),
        ("surface_raised", p.surface_raised),
        ("surface_hover", p.surface_hover),
        ("border", p.border),
        ("track", p.track),
        ("text", p.text),
        ("text_muted", p.text_muted),
        ("accent", p.accent),
        ("accent_hover", p.accent_hover),
        ("on_accent", p.on_accent),
        ("accent_text", p.accent_text),
        ("accent_soft", p.accent_soft),
        ("success", p.success),
        ("warning", p.warning),
        ("danger", p.danger),
        ("info", p.info),
        ("focus_ring", p.focus_ring),
        ("scrim", p.scrim),
    ];
    let cells = body.grid(5, 64.0, space::S12, space::S12, tokens.len());
    for (cell, (name, color)) in cells.iter().zip(tokens) {
        draw_rounded_rectangle(cell.x, cell.y, cell.w, 40.0, radius::CHIP, c(color));
        // Outline so tokens close to the card colour stay visible.
        draw_rounded_rectangle_lines(cell.x, cell.y, cell.w, 40.0, radius::CHIP, 1.0, c(p.border));
        draw_styled_ellipsized(
            name,
            cell.x,
            cell.y + 44.0,
            cell.w,
            TextStyle::Caption,
            c(p.text),
        );
    }
}

fn draw_notes_card(r: Rect, p: &Palette) {
    let body = card(r, "Note colours", p);
    let cells = body.grid(
        NOTE_PALETTE.len(),
        56.0,
        space::S12,
        0.0,
        NOTE_PALETTE.len(),
    );
    for (cell, color) in cells.iter().zip(NOTE_PALETTE) {
        draw_rounded_rectangle(cell.x, cell.y, cell.w, cell.h, radius::CHIP, c(color));
    }
}

fn draw_fit_card(r: Rect, p: &Palette) {
    let body = card(r, "Fit: ellipsis, wrapping, fallback glyphs", p);
    let boxed = Rect::new(body.x, body.y, BOX_W, 176.0);
    draw_rounded_rectangle_lines(
        boxed.x,
        boxed.y,
        boxed.w,
        boxed.h,
        radius::CHIP,
        2.0,
        c(p.accent),
    );
    let inner = boxed.inset(space::S12);
    draw_styled_ellipsized(
        LONG_TITLE,
        inner.x,
        inner.y,
        inner.w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    draw_wrapped(
        PARAGRAPH,
        inner.x,
        inner.y + 40.0,
        inner.w,
        TextStyle::Body,
        c(p.text),
        Some(3),
    );

    let x = boxed.right() + space::S32;
    draw_styled(
        "Glyph fallback",
        x,
        body.y,
        TextStyle::Caption,
        c(p.text_muted),
    );
    draw_styled(GLYPHS, x, body.y + 24.0, TextStyle::H3, c(p.text));

    // One word longer than the box must break across lines and stay inside.
    let long = Rect::new(x, body.y + 80.0, BOX_W, 96.0);
    draw_rounded_rectangle_lines(
        long.x,
        long.y,
        long.w,
        long.h,
        radius::CHIP,
        2.0,
        c(p.accent),
    );
    let inner = long.inset(space::S12);
    draw_wrapped(
        PATH,
        inner.x,
        inner.y,
        inner.w,
        TextStyle::Small,
        c(p.text),
        Some(3),
    );
}

#[cfg(test)]
mod snapshot {
    use super::*;
    use crate::gfx;
    use neothesia_core::design::studio::ThemeKind;

    /// Writes `design/studio-stage/0a/specimen-<theme>.png` through an offscreen wgpu
    /// render. Ignored by default (needs a GPU or software Vulkan adapter); see the note.
    #[test]
    #[ignore = "needs a GPU or software GL adapter; writes PNGs, see docs/superpowers/notes/2026-12-20-screenshot-harness.md"]
    fn write_specimen_pngs() {
        let out =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/0a");
        std::fs::create_dir_all(&out).unwrap();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            let image = crate::ui::theme::with_theme(kind, || {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H))
                    .with_pixels_per_point(1.0)
                    .wgpu()
                    .build_ui(|ui| {
                        let ctx = ui.ctx().clone();
                        ctx.set_fonts(gfx::font_definitions());
                        gfx::begin_frame(&ctx);
                        gfx::set_virtual_camera(crate::gfx::VIRTUAL_W);
                        draw_specimen(Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H));
                        gfx::end_frame();
                    });
                harness.run();
                harness.render().expect("offscreen render")
            });
            image
                .save(out.join(format!("specimen-{}.png", kind.id())))
                .unwrap();
        }
    }
}
