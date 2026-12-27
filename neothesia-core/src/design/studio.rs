//! Studio Stage design tokens: palettes per theme, note palette, type styles and metrics.
//!
//! All values are copied from `docs/superpowers/specs/2026-12-20-ui-redesign-design.md`.

use std::cell::Cell;
use std::sync::atomic::{AtomicU16, Ordering};

/// An 8-bit RGBA colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    /// Opaque colour from `0xRRGGBB`.
    pub const fn hex(rgb: u32) -> Rgba {
        Rgba {
            r: ((rgb >> 16) & 0xFF) as u8,
            g: ((rgb >> 8) & 0xFF) as u8,
            b: (rgb & 0xFF) as u8,
            a: 255,
        }
    }

    /// Same colour with the given alpha.
    pub const fn alpha(self, a: u8) -> Rgba {
        Rgba { a, ..self }
    }
}

const fn h(rgb: u32) -> Rgba {
    Rgba::hex(rgb)
}

/// Semantic colour tokens; each theme fills all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bg: Rgba,
    pub sidebar: Rgba,
    pub surface: Rgba,
    pub surface_raised: Rgba,
    pub surface_hover: Rgba,
    pub border: Rgba,
    pub track: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub on_accent: Rgba,
    pub accent_text: Rgba,
    pub accent_soft: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub danger: Rgba,
    pub info: Rgba,
    pub focus_ring: Rgba,
    pub scrim: Rgba,
}

pub const DARK: Palette = Palette {
    bg: h(0x141416),
    sidebar: h(0x19191C),
    surface: h(0x1E1E22),
    surface_raised: h(0x25252A),
    surface_hover: h(0x2B2B31),
    border: h(0x3A3A41),
    track: h(0x2E2E34),
    text: h(0xF2F0EC),
    text_muted: h(0xA3A09A),
    accent: h(0xF2A93B),
    accent_hover: h(0xFFC46B),
    on_accent: h(0x1A1200),
    accent_text: h(0xF2A93B),
    accent_soft: h(0x3A3226),
    success: h(0x5FD08A),
    warning: h(0xF2C94C),
    danger: h(0xFF5A5F),
    info: h(0x7AA7FF),
    focus_ring: h(0xF2A93B),
    scrim: h(0x000000).alpha(153),
};

pub const LIGHT: Palette = Palette {
    bg: h(0xF6F4F0),
    sidebar: h(0xFFFFFF),
    surface: h(0xFFFFFF),
    surface_raised: h(0xF0EDE7),
    surface_hover: h(0xE8E4DC),
    border: h(0xDDD8CF),
    track: h(0xE3DED4),
    text: h(0x1B1A17),
    text_muted: h(0x5F5B54),
    accent: h(0xF2A93B),
    accent_hover: h(0xE0952A),
    on_accent: h(0x1A1200),
    accent_text: h(0x8F5300),
    accent_soft: h(0xFBE9CC),
    success: h(0x17703E),
    warning: h(0x7A5E00),
    danger: h(0xC62828),
    info: h(0x2B59C4),
    focus_ring: h(0x8F5300),
    scrim: h(0x1B1A17).alpha(102),
};

pub const HIGH_CONTRAST: Palette = Palette {
    bg: h(0x000000),
    sidebar: h(0x000000),
    surface: h(0x0D0D0D),
    surface_raised: h(0x1A1A1A),
    surface_hover: h(0x262626),
    border: h(0xFFFFFF),
    track: h(0x4D4D4D),
    text: h(0xFFFFFF),
    text_muted: h(0xE0E0E0),
    accent: h(0xFFC233),
    accent_hover: h(0xFFD466),
    on_accent: h(0x000000),
    accent_text: h(0xFFC233),
    accent_soft: h(0x3D2E00),
    success: h(0x66FF99),
    warning: h(0xFFE14D),
    danger: h(0xFF6666),
    info: h(0x99BBFF),
    focus_ring: h(0xFFFFFF),
    scrim: h(0x000000).alpha(204),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeKind {
    #[default]
    Dark,
    Light,
    HighContrast,
}

impl ThemeKind {
    pub fn palette(self) -> &'static Palette {
        match self {
            ThemeKind::Dark => &DARK,
            ThemeKind::Light => &LIGHT,
            ThemeKind::HighContrast => &HIGH_CONTRAST,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ThemeKind::Dark => "dark",
            ThemeKind::Light => "light",
            ThemeKind::HighContrast => "high_contrast",
        }
    }

    pub fn from_id(s: &str) -> Option<ThemeKind> {
        match s {
            "dark" => Some(ThemeKind::Dark),
            "light" => Some(ThemeKind::Light),
            "high_contrast" => Some(ThemeKind::HighContrast),
            _ => None,
        }
    }
}

/// Falling-note / track / song-icon colours, shared by all themes:
/// amber, blue, coral, teal, violet, lime, pink, sand.
pub const NOTE_PALETTE: [Rgba; 8] = [
    h(0xF2A93B),
    h(0x7AA7FF),
    h(0xFF7A59),
    h(0x4FD1C5),
    h(0xB49CFF),
    h(0xB8E05A),
    h(0xFF8FB1),
    h(0xE6D3A3),
];

/// The right hand by pitch class, C first: amber, darker to lighter.
pub const HAND_RIGHT_SHADES: [Rgba; 12] = [
    h(0xD36C1B),
    h(0xD87722),
    h(0xDD832A),
    h(0xE18E33),
    h(0xE5993D),
    h(0xE9A448),
    h(0xEDAF52),
    h(0xF1BA5E),
    h(0xF4C569),
    h(0xF8D076),
    h(0xFBDB82),
    h(0xFEE58F),
];

/// The left hand by pitch class, C first: blue, darker to lighter.
pub const HAND_LEFT_SHADES: [Rgba; 12] = [
    h(0x5E75E7),
    h(0x5F80EB),
    h(0x618DEF),
    h(0x6498F2),
    h(0x6AA4F4),
    h(0x71AFF7),
    h(0x79BAF9),
    h(0x84C4FA),
    h(0x90CEFC),
    h(0x9CD7FE),
    h(0xAAE1FF),
    h(0xB9EAFF),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Sora,
    Inter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextStyle {
    Display,
    H1,
    H2,
    H3,
    Body,
    BodyStrong,
    Small,
    Caption,
    Overline,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeSpec {
    pub family: Family,
    pub weight: u16,
    /// Virtual px.
    pub size: f32,
    /// Virtual px.
    pub line_height: f32,
    /// Letter spacing in em.
    pub tracking_em: f32,
    pub uppercase: bool,
}

const fn ts(
    family: Family,
    weight: u16,
    size: f32,
    line_height: f32,
    tracking_em: f32,
    uppercase: bool,
) -> TypeSpec {
    TypeSpec {
        family,
        weight,
        size,
        line_height,
        tracking_em,
        uppercase,
    }
}

static TEXT_SCALE_PCT: AtomicU16 = AtomicU16::new(100);

thread_local! {
    static TEXT_SCALE_OVERRIDE: Cell<Option<u16>> = const { Cell::new(None) };
}

fn valid_scale_pct(pct: u16) -> u16 {
    match pct {
        100 | 115 | 130 => pct,
        _ => 100,
    }
}

fn text_scale_pct() -> u16 {
    TEXT_SCALE_OVERRIDE
        .with(|o| o.get())
        .unwrap_or_else(|| TEXT_SCALE_PCT.load(Ordering::Relaxed))
}

/// Set the process-wide text scale in percent: 100, 115 or 130 (anything else is 100).
pub fn set_text_scale(pct: u16) {
    TEXT_SCALE_PCT.store(valid_scale_pct(pct), Ordering::Relaxed);
}

/// The active text scale as a factor (1.0, 1.15 or 1.3). A thread-local override wins.
pub fn text_scale() -> f32 {
    text_scale_pct() as f32 / 100.0
}

/// Run `f` with `pct` as this thread's text scale, leaving the process-wide scale untouched
/// (a screen drawn at a fixed scale, and the tests).
pub fn with_text_scale<R>(pct: u16, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<u16>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEXT_SCALE_OVERRIDE.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(TEXT_SCALE_OVERRIDE.with(|o| o.replace(Some(valid_scale_pct(pct)))));
    f()
}

impl TextStyle {
    /// The style at the active text scale: `size` and `line_height` are scaled.
    pub fn spec(self) -> TypeSpec {
        let base = self.base_spec();
        let pct = text_scale_pct() as f32;
        TypeSpec {
            size: base.size * pct / 100.0,
            line_height: base.line_height * pct / 100.0,
            ..base
        }
    }

    /// The style at 100 %, ignoring the text scale.
    pub fn base_spec(self) -> TypeSpec {
        use Family::{Inter, Sora};
        match self {
            TextStyle::Display => ts(Sora, 800, 72.0, 74.0, -0.04, false),
            TextStyle::H1 => ts(Sora, 700, 36.0, 44.0, -0.02, false),
            TextStyle::H2 => ts(Sora, 700, 26.0, 32.0, 0.0, false),
            TextStyle::H3 => ts(Sora, 600, 22.0, 28.0, 0.0, false),
            TextStyle::Body => ts(Inter, 400, 20.0, 28.0, 0.0, false),
            TextStyle::BodyStrong => ts(Inter, 600, 20.0, 28.0, 0.0, false),
            TextStyle::Small => ts(Inter, 500, 18.0, 24.0, 0.0, false),
            TextStyle::Caption => ts(Inter, 500, 16.0, 20.0, 0.0, false),
            TextStyle::Overline => ts(Inter, 600, 16.0, 20.0, 0.12, true),
        }
    }
}

/// Spacing scale and page metrics (virtual px).
pub mod space {
    pub const S4: f32 = 4.0;
    pub const S8: f32 = 8.0;
    pub const S12: f32 = 12.0;
    pub const S16: f32 = 16.0;
    pub const S20: f32 = 20.0;
    pub const S24: f32 = 24.0;
    pub const S32: f32 = 32.0;
    pub const S40: f32 = 40.0;
    pub const S48: f32 = 48.0;
    pub const S64: f32 = 64.0;
    pub const PAGE_X: f32 = 56.0;
    pub const PAGE_TOP: f32 = 44.0;
    pub const CARD_GAP: f32 = 24.0;
    pub const CARD_PAD: f32 = 28.0;
}

pub mod radius {
    pub const CHIP: f32 = 8.0;
    pub const CONTROL: f32 = 12.0;
    pub const CARD: f32 = 18.0;
    pub const HERO: f32 = 24.0;
    pub const FULL: f32 = 9999.0;
}

pub mod size {
    pub const CONTROL_PRIMARY: f32 = 56.0;
    pub const CONTROL: f32 = 48.0;
    pub const CONTROL_COMPACT: f32 = 44.0;
    pub const HIT_MIN: f32 = 44.0;
    pub const SIDEBAR: f32 = 300.0;
    pub const SIDEBAR_RAIL: f32 = 104.0;
    /// Sidebar collapses to the rail below this virtual width.
    pub const RAIL_BELOW_WIDTH: f32 = 1600.0;
}

/// Elevation shadows. The colour is always black; `alpha` is its opacity (0..=1).
pub mod shadow {
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Shadow {
        pub y: f32,
        pub blur: f32,
        pub alpha: f32,
    }

    /// Popovers, menus and dialogs.
    pub const POPOVER: Shadow = Shadow {
        y: 16.0,
        blur: 48.0,
        alpha: 0.50,
    };
    /// Popovers, menus and dialogs in the Light theme, where 50% black is too heavy.
    pub const POPOVER_LIGHT: Shadow = Shadow {
        y: 16.0,
        blur: 48.0,
        alpha: 0.16,
    };
    /// Cards in the Light theme.
    pub const CARD_LIGHT: Shadow = Shadow {
        y: 1.0,
        blur: 3.0,
        alpha: 0.06,
    };
    /// Panels floating over the notes in the play view (the HUD's cards).
    pub const FLOATING: Shadow = Shadow {
        y: 8.0,
        blur: 24.0,
        alpha: 0.35,
    };
}

pub mod motion {
    pub const HOVER_MS: u32 = 120;
    pub const PRESS_MS: u32 = 90;
    pub const PRESS_SCALE: f32 = 0.98;
    pub const PANEL_MS: u32 = 180;
    pub const PAGE_MS: u32 = 220;
    pub const PAGE_SLIDE: f32 = 16.0;
}

fn linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(c: Rgba) -> f32 {
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

/// WCAG 2 contrast ratio (alpha ignored).
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [ThemeKind; 3] = [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast];

    const ALL_STYLES: [TextStyle; 9] = [
        TextStyle::Display,
        TextStyle::H1,
        TextStyle::H2,
        TextStyle::H3,
        TextStyle::Body,
        TextStyle::BodyStrong,
        TextStyle::Small,
        TextStyle::Caption,
        TextStyle::Overline,
    ];

    #[test]
    fn default_text_scale_leaves_specs_unchanged() {
        assert_eq!(text_scale(), 1.0);
        for style in ALL_STYLES {
            assert_eq!(style.spec(), style.base_spec());
        }
    }

    #[test]
    fn text_scale_130_scales_size_and_line_height() {
        with_text_scale(130, || {
            assert_eq!(text_scale(), 1.3);
            let body = TextStyle::Body.spec();
            assert_eq!((body.size, body.line_height), (26.0, 36.4));
            let caption = TextStyle::Caption.spec();
            assert_eq!((caption.size, caption.line_height), (20.8, 26.0));
            assert_eq!(body.tracking_em, TextStyle::Body.base_spec().tracking_em);
        });
        with_text_scale(115, || assert_eq!(text_scale(), 1.15));
    }

    #[test]
    fn unsupported_text_scale_falls_back_to_100() {
        set_text_scale(120);
        assert_eq!(text_scale(), 1.0);
        with_text_scale(120, || assert_eq!(text_scale(), 1.0));
    }

    #[test]
    fn text_scale_is_restored_after_a_panic() {
        let result = std::panic::catch_unwind(|| with_text_scale(130, || panic!("boom")));
        assert!(result.is_err());
        assert_eq!(text_scale(), 1.0);
        assert_eq!(TextStyle::Caption.spec().size, 16.0);
    }

    #[test]
    fn text_scale_override_does_not_leak() {
        with_text_scale(130, || {
            with_text_scale(115, || assert_eq!(text_scale(), 1.15));
            assert_eq!(text_scale(), 1.3);
        });
        assert_eq!(text_scale(), 1.0);
        assert_eq!(TextStyle::H1.spec(), TextStyle::H1.base_spec());
    }

    #[test]
    fn dark_values_match_spec() {
        assert_eq!(DARK.bg, Rgba::hex(0x141416));
        assert_eq!(DARK.accent, Rgba::hex(0xF2A93B));
        assert_eq!(DARK.on_accent, Rgba::hex(0x1A1200));
        assert_eq!(LIGHT.accent_text, Rgba::hex(0x8F5300));
        assert_eq!(HIGH_CONTRAST.focus_ring, Rgba::hex(0xFFFFFF));
        assert_eq!(DARK.scrim, Rgba::hex(0x000000).alpha(153));
    }

    #[test]
    fn text_tokens_meet_contrast() {
        for kind in ALL {
            let p = kind.palette();
            let fgs = [
                ("text", p.text),
                ("text_muted", p.text_muted),
                ("accent_text", p.accent_text),
                ("success", p.success),
                ("warning", p.warning),
                ("danger", p.danger),
                ("info", p.info),
            ];
            let bgs = [
                ("bg", p.bg),
                ("sidebar", p.sidebar),
                ("surface", p.surface),
                ("surface_raised", p.surface_raised),
            ];
            for (fname, fg) in fgs {
                for (bname, bg) in bgs {
                    let r = contrast_ratio(fg, bg);
                    assert!(r >= 4.5, "{kind:?}: {fname} on {bname} = {r:.2}");
                }
            }
            let r = contrast_ratio(p.on_accent, p.accent);
            assert!(r >= 4.5, "{kind:?}: on_accent on accent = {r:.2}");
        }
    }

    #[test]
    fn shadow_tokens_match_spec() {
        use shadow::{CARD_LIGHT, POPOVER, POPOVER_LIGHT};
        assert_eq!(
            (POPOVER_LIGHT.y, POPOVER_LIGHT.blur, POPOVER_LIGHT.alpha),
            (16.0, 48.0, 0.16)
        );
        assert_eq!((POPOVER.y, POPOVER.blur, POPOVER.alpha), (16.0, 48.0, 0.50));
        assert_eq!(
            (CARD_LIGHT.y, CARD_LIGHT.blur, CARD_LIGHT.alpha),
            (1.0, 3.0, 0.06)
        );
    }

    #[test]
    fn note_palette_order() {
        assert_eq!(NOTE_PALETTE[0], Rgba::hex(0xF2A93B));
        assert_eq!(NOTE_PALETTE[7], Rgba::hex(0xE6D3A3));
    }

    #[test]
    fn type_scale_matches_spec() {
        let d = TextStyle::Display.spec();
        assert_eq!(
            (
                d.family,
                d.weight,
                d.size,
                d.line_height,
                d.tracking_em,
                d.uppercase
            ),
            (Family::Sora, 800, 72.0, 74.0, -0.04, false)
        );
        let b = TextStyle::Body.spec();
        assert_eq!(
            (
                b.family,
                b.weight,
                b.size,
                b.line_height,
                b.tracking_em,
                b.uppercase
            ),
            (Family::Inter, 400, 20.0, 28.0, 0.0, false)
        );
        let o = TextStyle::Overline.spec();
        assert_eq!(
            (
                o.family,
                o.weight,
                o.size,
                o.line_height,
                o.tracking_em,
                o.uppercase
            ),
            (Family::Inter, 600, 16.0, 20.0, 0.12, true)
        );
        assert_eq!(TextStyle::Caption.spec().size, 16.0);
        for s in [
            TextStyle::Display,
            TextStyle::H1,
            TextStyle::H2,
            TextStyle::H3,
            TextStyle::Body,
            TextStyle::BodyStrong,
            TextStyle::Small,
            TextStyle::Caption,
            TextStyle::Overline,
        ] {
            assert!(s.spec().size >= 16.0, "{s:?} below minimum size");
        }
    }

    #[test]
    fn theme_ids_round_trip() {
        for k in ALL {
            assert_eq!(ThemeKind::from_id(k.id()), Some(k));
        }
        assert_eq!(ThemeKind::from_id("nope"), None);
    }
}
