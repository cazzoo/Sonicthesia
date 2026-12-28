//! Text: the game's fonts, drawing at a baseline, and measuring.
//!
//! Each family ends with egui's symbol and emoji fonts, so characters the
//! main fonts lack (★, ✓, 👤 …) fall back to a real glyph instead of a box.

use std::cell::RefCell;
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, Shape};

use neothesia_core::design::studio;

use super::{Color, Transform, paint};

const SPACE_GROTESK: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../assets/fonts/SpaceGrotesk.ttf"
));
const INTER: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../assets/fonts/Inter-Regular.ttf"
));

macro_rules! font_bytes {
    ($file:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../assets/fonts/",
            $file
        ))
    };
}

const SORA_600: &[u8] = font_bytes!("Sora-SemiBold.ttf");
const SORA_700: &[u8] = font_bytes!("Sora-Bold.ttf");
const SORA_800: &[u8] = font_bytes!("Sora-ExtraBold.ttf");
const INTER_500: &[u8] = font_bytes!("Inter-Medium.ttf");
const INTER_600: &[u8] = font_bytes!("Inter-SemiBold.ttf");
/// Bravura (SIL OFL, `assets/fonts/OFL-Bravura.txt`): the music symbols, at SMuFL points.
const BRAVURA: &[u8] = font_bytes!("Bravura.otf");
const MONO: &[u8] = font_bytes!("JetBrainsMono-Regular.ttf");

/// Which typeface to draw with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    /// Inter, for everything else.
    Body,
    Sora600,
    Sora700,
    Sora800,
    Inter500,
    Inter600,
    /// Music symbols only.
    Music,
    /// JetBrains Mono, for code.
    Mono,
}

impl Font {
    fn family(self) -> FontFamily {
        match self {
            Font::Body => FontFamily::Proportional,
            Font::Sora600 => FontFamily::Name("sora-600".into()),
            Font::Sora700 => FontFamily::Name("sora-700".into()),
            Font::Sora800 => FontFamily::Name("sora-800".into()),
            Font::Inter500 => FontFamily::Name("inter-500".into()),
            Font::Inter600 => FontFamily::Name("inter-600".into()),
            Font::Music => FontFamily::Name("music".into()),
            Font::Mono => FontFamily::Name("mono".into()),
        }
    }
}

/// The bundled font nearest to `weight` in `family`.
pub fn font_for(family: studio::Family, weight: u16) -> Font {
    match family {
        studio::Family::Sora => match weight {
            ..=650 => Font::Sora600,
            651..=750 => Font::Sora700,
            _ => Font::Sora800,
        },
        studio::Family::Inter => match weight {
            ..=450 => Font::Body,
            451..=550 => Font::Inter500,
            _ => Font::Inter600,
        },
    }
}

pub static BODY: Font = Font::Body;

/// The game's fonts, each followed by egui's symbol and emoji fallbacks.
pub fn font_definitions() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    defs.font_data.insert(
        "SpaceGrotesk".into(),
        Arc::new(FontData::from_static(SPACE_GROTESK)),
    );
    defs.font_data
        .insert("Inter".into(), Arc::new(FontData::from_static(INTER)));

    for (name, bytes) in [
        ("Sora-SemiBold", SORA_600),
        ("Sora-Bold", SORA_700),
        ("Sora-ExtraBold", SORA_800),
        ("Inter-Medium", INTER_500),
        ("Inter-SemiBold", INTER_600),
        ("Bravura", BRAVURA),
        ("JetBrainsMono-Regular", MONO),
    ] {
        defs.font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }

    // egui's defaults: [Ubuntu-Light, egui-icons, NotoEmoji, emoji-icon-font].
    let fallbacks = defs.families[&FontFamily::Proportional].clone();
    let with_fallbacks = |first: &[&str]| -> Vec<String> {
        first
            .iter()
            .map(|s| s.to_string())
            .chain(fallbacks.iter().cloned())
            .collect()
    };
    defs.families.insert(
        FontFamily::Name("headline".into()),
        with_fallbacks(&["SpaceGrotesk", "Inter"]),
    );
    for (family, first) in [
        ("sora-600", "Sora-SemiBold"),
        ("sora-700", "Sora-Bold"),
        ("sora-800", "Sora-ExtraBold"),
    ] {
        defs.families.insert(
            FontFamily::Name(family.into()),
            with_fallbacks(&[first, "Inter"]),
        );
    }
    for (family, first) in [
        ("inter-500", "Inter-Medium"),
        ("inter-600", "Inter-SemiBold"),
        ("music", "Bravura"),
        ("mono", "JetBrainsMono-Regular"),
    ] {
        defs.families
            .insert(FontFamily::Name(family.into()), with_fallbacks(&[first]));
    }
    defs.families
        .insert(FontFamily::Proportional, with_fallbacks(&["Inter"]));
    defs
}

thread_local! {
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
}

pub(super) fn set_context(ctx: &egui::Context) {
    CTX.with_borrow_mut(|c| {
        if c.as_ref() != Some(ctx) {
            *c = Some(ctx.clone());
        }
    });
}

/// The app's context, or a headless one (tests, before the first frame).
fn context() -> egui::Context {
    CTX.with_borrow_mut(|c| {
        c.get_or_insert_with(|| {
            let ctx = egui::Context::default();
            ctx.set_fonts(font_definitions());
            // Fonts load on the first pass; nothing is rendered, so drop its textures.
            ctx.run_ui(egui::RawInput::default(), |_| {})
                .textures_delta
                .clear();
            ctx
        })
        .clone()
    })
}

/// Size of a piece of text, in the units it was drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextDimensions {
    pub width: f32,
    pub height: f32,
    /// Distance from the top of the text to its baseline.
    pub offset_y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct TextParams<'a> {
    pub font: Option<&'a Font>,
    pub font_size: u16,
    pub font_scale: f32,
    pub color: Color,
}

impl Default for TextParams<'_> {
    fn default() -> Self {
        Self {
            font: None,
            font_size: 20,
            font_scale: 1.0,
            color: super::WHITE,
        }
    }
}

fn layout(
    ctx: &egui::Context,
    text: &str,
    font: Font,
    size_px: f32,
    color: egui::Color32,
    letter_spacing_px: f32,
) -> Arc<egui::Galley> {
    let format = egui::TextFormat {
        font_id: FontId::new(size_px, font.family()),
        color,
        extra_letter_spacing: letter_spacing_px,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = f32::INFINITY;
    ctx.fonts_mut(|f| f.layout_job(job))
}

/// Distance from the galley's top to the first row's baseline.
fn baseline(galley: &egui::Galley) -> f32 {
    galley
        .rows
        .first()
        .map(|r| r.pos.y + r.row.glyphs.first().map_or(r.row.size.y * 0.8, |g| g.pos.y))
        .unwrap_or(0.0)
}

fn dimensions(galley: &egui::Galley, scale: f32) -> TextDimensions {
    let base = baseline(galley) / scale;
    TextDimensions {
        width: galley.size().x / scale,
        height: base,
        offset_y: base,
    }
}

/// Draw `text` with its baseline at `y`.
fn draw(text: &str, x: f32, y: f32, size: f32, font: Font, color: Color) -> TextDimensions {
    draw_spaced(text, x, y, size, font, color, 0.0)
}

/// [`draw`] with `spacing` extra virtual px after every character.
pub(super) fn draw_spaced(
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    font: Font,
    color: Color,
    spacing: f32,
) -> TextDimensions {
    if text.is_empty() || size <= 0.0 {
        return TextDimensions::default();
    }
    let mut dims = TextDimensions::default();
    paint(|t: &Transform, shapes| {
        let ctx = context();
        let c = color.to_egui();
        let galley = layout(&ctx, text, font, size * t.scale, c, spacing * t.scale);
        let base = baseline(&galley);
        let pos = t.apply(x, y) - egui::vec2(0.0, base);
        dims = dimensions(&galley, t.scale);
        shapes.push(Shape::galley(pos, galley, c));
    });
    dims
}

/// Draw a SMuFL symbol with its origin exactly at `(x, y)`, on a staff whose lines are
/// `space` apart. One em of a SMuFL font is four staff spaces and its origins sit on the
/// baseline.
pub fn draw_glyph(glyph: char, x: f32, y: f32, space: f32, color: Color) {
    let mut buffer = [0; 4];
    draw(
        glyph.encode_utf8(&mut buffer),
        x,
        y,
        4.0 * space,
        Font::Music,
        color,
    );
}

/// Draw `text` in the body font with its baseline at `y`.
pub fn draw_text(text: &str, x: f32, y: f32, font_size: f32, color: Color) -> TextDimensions {
    draw(text, x, y, font_size, Font::Body, color)
}

pub fn draw_text_ex(text: &str, x: f32, y: f32, params: TextParams) -> TextDimensions {
    let font = params.font.copied().unwrap_or(Font::Body);
    draw(
        text,
        x,
        y,
        params.font_size as f32 * params.font_scale,
        font,
        params.color,
    )
}

/// Measure `text` as [`draw_text_ex`] would draw it.
pub fn measure_text(text: &str, font: Option<&Font>, font_size: u16, scale: f32) -> TextDimensions {
    measure(
        text,
        font.copied().unwrap_or(Font::Body),
        font_size as f32 * scale,
    )
}

pub fn measure(text: &str, font: Font, size: f32) -> TextDimensions {
    measure_spaced(text, font, size, 0.0)
}

/// The current virtual-canvas scale (1 outside the virtual camera).
fn current_transform() -> Transform {
    super::FRAME.with_borrow(|f| {
        f.as_ref().map_or(Transform::IDENTITY, |f| {
            if f.virtual_on {
                f.transform
            } else {
                Transform::IDENTITY
            }
        })
    })
}

/// Where each character of `line` starts in the code font, in virtual px from the start of
/// the line, plus the width of the whole line: `chars + 1` values.
pub fn code_line_xs(line: &str, size: f32) -> Vec<f32> {
    let scale = current_transform().scale;
    let galley = layout(
        &context(),
        line,
        Font::Mono,
        size * scale,
        egui::Color32::WHITE,
        0.0,
    );
    let mut xs = vec![0.0];
    if let Some(row) = galley.rows.first() {
        xs = row.row.glyphs.iter().map(|g| g.pos.x / scale).collect();
        xs.push(row.row.size.x / scale);
    }
    xs
}

/// Draw one line of code, `spans` being consecutive pieces in their colours, vertically
/// centred in `[top, top + line_h]`.
pub fn draw_code_line(spans: &[(&str, Color)], x: f32, top: f32, line_h: f32, size: f32) {
    if spans.iter().all(|(s, _)| s.is_empty()) || size <= 0.0 {
        return;
    }
    paint(|t: &Transform, shapes| {
        let ctx = context();
        let font_id = FontId::new(size * t.scale, Font::Mono.family());
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        for (text, color) in spans {
            let format = egui::TextFormat {
                font_id: font_id.clone(),
                color: color.to_egui(),
                ..Default::default()
            };
            job.append(text, 0.0, format);
        }
        let galley = ctx.fonts_mut(|f| f.layout_job(job));
        let pos = t.apply(x, top) + egui::vec2(0.0, (line_h * t.scale - galley.size().y) / 2.0);
        shapes.push(Shape::galley(pos, galley, egui::Color32::WHITE));
    });
}

/// Height of the first text row of `text` (the glyph box), in virtual px.
pub(super) fn row_height(text: &str, font: Font, size: f32) -> f32 {
    if text.is_empty() || size <= 0.0 {
        return 0.0;
    }
    let scale = super::FRAME.with_borrow(|f| {
        f.as_ref()
            .map_or(1.0, |f| if f.virtual_on { f.transform.scale } else { 1.0 })
    });
    let galley = layout(
        &context(),
        text,
        font,
        size * scale,
        egui::Color32::WHITE,
        0.0,
    );
    galley.rows.first().map_or(0.0, |r| r.row.size.y / scale)
}

/// [`measure`] with `spacing` extra virtual px after every character.
pub(super) fn measure_spaced(text: &str, font: Font, size: f32, spacing: f32) -> TextDimensions {
    if text.is_empty() || size <= 0.0 {
        return TextDimensions::default();
    }
    // Lay out at the size it will be drawn, so measurements match the pixels.
    let t = super::FRAME.with_borrow(|f| {
        f.as_ref().map_or(Transform::IDENTITY, |f| {
            if f.virtual_on {
                f.transform
            } else {
                Transform::IDENTITY
            }
        })
    });
    let galley = layout(
        &context(),
        text,
        font,
        size * t.scale,
        egui::Color32::WHITE,
        spacing * t.scale,
    );
    dimensions(&galley, t.scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every non-ASCII character in the game's source has a glyph, so no text
    /// shows up as a box.
    #[test]
    fn every_character_in_the_ui_has_a_glyph() {
        let mut chars = std::collections::BTreeSet::new();
        let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut dirs = vec![std::path::PathBuf::from(src)];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for line in text.lines() {
                        // Only string literals reach the screen; skip comments.
                        let code = line.trim_start();
                        if code.starts_with("//") {
                            continue;
                        }
                        let mut in_str = false;
                        for c in code.chars() {
                            if c == '"' {
                                in_str = !in_str;
                            } else if in_str && !c.is_ascii() && !c.is_control() {
                                chars.insert(c);
                            }
                        }
                    }
                }
            }
        }

        let ctx = context();
        for family in [FontFamily::Name("headline".into()), Font::Body.family()] {
            let missing: String = ctx.fonts_mut(|f| {
                chars
                    .iter()
                    .filter(|c| !f.has_glyph(&FontId::new(20.0, family.clone()), **c))
                    .collect()
            });
            assert!(missing.is_empty(), "{family:?} has no glyph for: {missing}");
        }
    }

    #[test]
    fn the_code_font_is_monospaced() {
        let narrow = code_line_xs("iiii", 18.0);
        let wide = code_line_xs("WWWW", 18.0);
        assert_eq!(narrow.len(), 5);
        assert!(narrow[4] > 0.0);
        assert!((narrow[4] - wide[4]).abs() < 0.5, "{narrow:?} {wide:?}");
        assert_eq!(code_line_xs("", 18.0), [0.0]);
        assert_eq!(code_line_xs("é\tx", 18.0).len(), 4);
    }

    const NEW_FONTS: [Font; 6] = [
        Font::Mono,
        Font::Sora600,
        Font::Sora700,
        Font::Sora800,
        Font::Inter500,
        Font::Inter600,
    ];

    #[test]
    fn new_fonts_are_registered() {
        for f in NEW_FONTS {
            assert!(measure("Clair de Lune", f, 72.0).width > 0.0, "{f:?}");
        }
    }

    #[test]
    fn weights_differ() {
        assert_ne!(
            measure("Clair de Lune", Font::Sora800, 72.0).width,
            measure("Clair de Lune", Font::Inter600, 72.0).width
        );
        assert_ne!(
            measure("Clair de Lune", Font::Sora600, 72.0).width,
            measure("Clair de Lune", Font::Sora800, 72.0).width
        );
        assert_ne!(
            measure("Clair de Lune", Font::Body, 72.0).width,
            measure("Clair de Lune", Font::Inter600, 72.0).width
        );
    }

    #[test]
    fn font_for_maps_weights() {
        use studio::Family::{Inter, Sora};
        assert_eq!(font_for(Sora, 800), Font::Sora800);
        assert_eq!(font_for(Sora, 600), Font::Sora600);
        assert_eq!(font_for(Sora, 700), Font::Sora700);
        assert_eq!(font_for(Inter, 400), Font::Body);
        assert_eq!(font_for(Inter, 500), Font::Inter500);
        assert_eq!(font_for(Inter, 600), Font::Inter600);
    }

    #[test]
    fn fallback_glyphs_have_width() {
        assert!(measure("★", Font::Sora700, 40.0).width > 0.0);
        assert!(
            measure("Für Elise \u{591c}\u{66f2}", Font::Inter500, 40.0).width
                > measure("Für Elise", Font::Inter500, 40.0).width
        );
    }

    #[test]
    fn measuring_scales_with_size() {
        let small = measure("Library", Font::Body, 16.0);
        let big = measure("Library", Font::Body, 32.0);
        assert!(small.width > 30.0 && small.width < 80.0, "{small:?}");
        assert!((big.width / small.width - 2.0).abs() < 0.1);
        assert!(small.offset_y > 10.0 && small.offset_y < 18.0, "{small:?}");
        assert_eq!(measure("", Font::Body, 16.0).width, 0.0);
    }
}
