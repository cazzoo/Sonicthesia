//! The active UI theme, readable from any thread.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use neothesia_core::design::studio::{Palette, Rgba, ThemeKind};

use crate::gfx::Color;

static ACTIVE: AtomicU8 = AtomicU8::new(0);
static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

/// Animations snap to their end state when this is on.
pub fn reduce_motion() -> bool {
    #[cfg(test)]
    if let Some(on) = REDUCE_OVERRIDE.with(|o| o.get()) {
        return on;
    }
    REDUCE_MOTION.load(Ordering::Relaxed)
}

#[cfg(test)]
thread_local! {
    static REDUCE_OVERRIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Run `f` with reduce motion forced on or off for this thread only.
#[cfg(test)]
pub fn with_reduce_motion<R>(on: bool, f: impl FnOnce() -> R) -> R {
    let prev = REDUCE_OVERRIDE.with(|o| o.replace(Some(on)));
    let r = f();
    REDUCE_OVERRIDE.with(|o| o.set(prev));
    r
}

pub fn set_reduce_motion(on: bool) {
    REDUCE_MOTION.store(on, Ordering::Relaxed);
}

fn to_u8(k: ThemeKind) -> u8 {
    match k {
        ThemeKind::Dark => 0,
        ThemeKind::Light => 1,
        ThemeKind::HighContrast => 2,
    }
}

thread_local! {
    static OVERRIDE: std::cell::Cell<Option<ThemeKind>> = const { std::cell::Cell::new(None) };
}

/// Run `f` with `k` as this thread's theme, leaving the process-wide theme untouched (a
/// stage drawn in its own theme inside a page, and the tests).
pub fn with_theme<R>(k: ThemeKind, f: impl FnOnce() -> R) -> R {
    let prev = OVERRIDE.with(|o| o.replace(Some(k)));
    let r = f();
    OVERRIDE.with(|o| o.set(prev));
    r
}

pub fn theme_kind() -> ThemeKind {
    if let Some(k) = OVERRIDE.with(|o| o.get()) {
        return k;
    }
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
    fn reduce_motion_flag_round_trips() {
        // No test sets the process-wide flag, so off is the baseline here.
        assert!(!reduce_motion());
        with_reduce_motion(true, || assert!(reduce_motion()));
        with_reduce_motion(false, || assert!(!reduce_motion()));
        assert!(!reduce_motion());
    }

    #[test]
    fn active_kind_round_trips() {
        // No test sets the process-wide theme, so Dark is the baseline here.
        assert_eq!(theme_kind(), ThemeKind::Dark);
        with_theme(ThemeKind::Light, || {
            assert_eq!(theme_kind(), ThemeKind::Light);
            assert_eq!(theme(), ThemeKind::Light.palette());
        });
        assert_eq!(theme_kind(), ThemeKind::Dark);
        // The atomic itself round-trips, restored to what it was.
        let prev = ACTIVE.load(Ordering::Relaxed);
        set_theme_kind(ThemeKind::HighContrast);
        assert_eq!(ACTIVE.load(Ordering::Relaxed), 2);
        ACTIVE.store(prev, Ordering::Relaxed);
    }
}
