//! The active UI theme, readable from any thread.

use std::sync::atomic::{AtomicU8, Ordering};

use neothesia_core::design::studio::{Palette, Rgba, ThemeKind};

use crate::gfx::Color;

static ACTIVE: AtomicU8 = AtomicU8::new(0);

fn to_u8(k: ThemeKind) -> u8 {
    match k {
        ThemeKind::Dark => 0,
        ThemeKind::Light => 1,
        ThemeKind::HighContrast => 2,
    }
}

pub fn theme_kind() -> ThemeKind {
    match ACTIVE.load(Ordering::Relaxed) {
        1 => ThemeKind::Light,
        2 => ThemeKind::HighContrast,
        _ => ThemeKind::Dark,
    }
}

pub fn set_theme_kind(k: ThemeKind) {
    ACTIVE.store(to_u8(k), Ordering::Relaxed);
}

/// Palette of the active theme.
pub fn theme() -> &'static Palette {
    theme_kind().palette()
}

/// Short conversion helper for draw calls.
pub fn c(token: Rgba) -> Color {
    Color::from(token)
}

/// Pick the theme: a valid `env_value` wins over `config_value`; Light and High contrast
/// need `dev_themes_enabled`; anything unknown is Dark.
pub fn resolve_theme(
    config_value: &str,
    env_value: Option<&str>,
    dev_themes_enabled: bool,
) -> ThemeKind {
    let kind = env_value
        .and_then(ThemeKind::from_id)
        .or_else(|| ThemeKind::from_id(config_value))
        .unwrap_or_default();
    if kind != ThemeKind::Dark && !dev_themes_enabled {
        return ThemeKind::Dark;
    }
    kind
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_defaults_to_dark() {
        assert_eq!(resolve_theme("dark", None, false), ThemeKind::Dark);
    }

    #[test]
    fn resolve_unknown_is_dark() {
        assert_eq!(resolve_theme("purple", Some("nope"), true), ThemeKind::Dark);
    }

    #[test]
    fn light_hidden_without_dev_flag() {
        assert_eq!(resolve_theme("light", None, false), ThemeKind::Dark);
        assert_eq!(resolve_theme("light", None, true), ThemeKind::Light);
    }

    #[test]
    fn env_wins() {
        assert_eq!(
            resolve_theme("dark", Some("high_contrast"), true),
            ThemeKind::HighContrast
        );
    }

    #[test]
    fn active_kind_round_trips() {
        set_theme_kind(ThemeKind::Light);
        assert_eq!(theme_kind(), ThemeKind::Light);
        assert_eq!(theme(), ThemeKind::Light.palette());
        set_theme_kind(ThemeKind::Dark);
        assert_eq!(theme_kind(), ThemeKind::Dark);
    }
}
