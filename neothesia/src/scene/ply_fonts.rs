//! Shared fonts for the screens: Space Grotesk for headlines, Inter for body
//! text (the Sonic Obsidian design system). The fonts are built into the
//! binary; see [`crate::gfx::font_definitions`].

use crate::gfx::{self, BODY, Color, Font};

pub fn body_font() -> Option<&'static Font> {
    Some(&BODY)
}

fn draw(text: &str, x: f32, y: f32, size: f32, font: &Font, color: Color) {
    gfx::draw_text_ex(
        text,
        x,
        y,
        gfx::TextParams {
            font: Some(font),
            font_size: size as u16,
            color,
            ..Default::default()
        },
    );
}

pub fn draw_body(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw(text, x, y, size, &BODY, color);
}

/// Numbers and codes (body font).
pub fn draw_mono(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw(text, x, y, size, &BODY, color);
}
