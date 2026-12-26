//! The active UI theme, readable from any thread.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use neothesia_core::design::studio::{Palette, Rgba, ThemeKind};

use crate::gfx::Color;
use crate::scene::ply_scene::SceneLayout;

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
    struct Restore(Option<bool>);
    impl Drop for Restore {
        fn drop(&mut self) {
            REDUCE_OVERRIDE.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(REDUCE_OVERRIDE.with(|o| o.replace(Some(on))));
    f()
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
    struct Restore(Option<ThemeKind>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(OVERRIDE.with(|o| o.replace(Some(k))));
    f()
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

/// The note palette entry of a hand: amber for the right hand, blue for the left.
pub fn hand_color(hand: impl Into<course_model::smf::Hand>) -> Rgba {
    use neothesia_core::design::studio::NOTE_PALETTE;
    match hand.into() {
        course_model::smf::Hand::Right => NOTE_PALETTE[0],
        course_model::smf::Hand::Left => NOTE_PALETTE[1],
    }
}

/// Pick the theme: a valid `env_value` wins over `config_value`; anything unknown is Dark.
pub fn resolve_theme(config_value: &str, env_value: Option<&str>) -> ThemeKind {
    env_value
        .and_then(ThemeKind::from_id)
        .or_else(|| ThemeKind::from_id(config_value))
        .unwrap_or_default()
}

/// The player's UI preferences, before the system theme and the scene are considered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiPrefs {
    /// The chosen theme: the saved one, or `SONICTHESIA_THEME` for this session.
    pub theme: ThemeKind,
    pub follow_system: bool,
    /// On when the setting or `SONICTHESIA_REDUCE_MOTION=1` says so.
    pub reduce_motion: bool,
    pub text_scale: u16,
}

/// What a frame draws with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePrefs {
    pub theme: ThemeKind,
    pub reduce_motion: bool,
    pub text_scale: u16,
}

/// Preferences from the saved settings and the start-up environment overrides.
pub fn ui_prefs(
    config: &neothesia_core::config::Config,
    theme_env: Option<ThemeKind>,
    reduce_motion_env: bool,
) -> UiPrefs {
    UiPrefs {
        theme: theme_env.unwrap_or_else(|| resolve_theme(config.ui_theme(), None)),
        follow_system: config.follow_system_theme(),
        reduce_motion: config.reduce_motion() || reduce_motion_env,
        text_scale: config.text_scale(),
    }
}

/// The start-up overrides: `SONICTHESIA_THEME` and `SONICTHESIA_REDUCE_MOTION=1`.
pub fn env_overrides() -> (Option<ThemeKind>, bool) {
    let theme = std::env::var("SONICTHESIA_THEME")
        .ok()
        .and_then(|v| ThemeKind::from_id(&v));
    let reduce_motion = std::env::var("SONICTHESIA_REDUCE_MOTION").as_deref() == Ok("1");
    (theme, reduce_motion)
}

/// Draw from here on with this frame's theme, motion and text size.
pub fn apply_frame_prefs(frame: FramePrefs) {
    set_theme_kind(frame.theme);
    set_reduce_motion(frame.reduce_motion);
    neothesia_core::design::studio::set_text_scale(frame.text_scale);
}

/// The play view and Free Play draw Light as Dark: the song lights up a dark stage.
pub fn stage_theme(k: ThemeKind) -> ThemeKind {
    match k {
        ThemeKind::Light => ThemeKind::Dark,
        other => other,
    }
}

/// Resolve this frame's theme, motion and text size.
///
/// Following the system picks Dark or Light, except that High contrast is never replaced,
/// and an unknown system theme keeps the chosen one. Letterbox scenes (legacy scenes) always
/// draw at 100 % text. The stage draws Light as Dark at the player's text scale.
pub fn frame_prefs(p: &UiPrefs, system: Option<egui::Theme>, layout: SceneLayout) -> FramePrefs {
    let theme = match (
        p.follow_system && p.theme != ThemeKind::HighContrast,
        system,
    ) {
        (true, Some(egui::Theme::Dark)) => ThemeKind::Dark,
        (true, Some(egui::Theme::Light)) => ThemeKind::Light,
        _ => p.theme,
    };
    let (theme, text_scale) = match layout {
        SceneLayout::Letterbox => (theme, 100),
        SceneLayout::Shell(_) | SceneLayout::FullFlex => (theme, p.text_scale),
        SceneLayout::Stage => (stage_theme(theme), p.text_scale),
    };
    FramePrefs {
        theme,
        reduce_motion: p.reduce_motion,
        text_scale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::shell::SidebarItem;

    fn prefs() -> UiPrefs {
        UiPrefs {
            theme: ThemeKind::Dark,
            follow_system: false,
            reduce_motion: false,
            text_scale: 100,
        }
    }

    #[test]
    fn resolve_defaults_to_dark() {
        assert_eq!(resolve_theme("dark", None), ThemeKind::Dark);
    }

    #[test]
    fn resolve_unknown_is_dark() {
        assert_eq!(resolve_theme("purple", Some("nope")), ThemeKind::Dark);
    }

    #[test]
    fn light_needs_no_flag() {
        assert_eq!(resolve_theme("light", None), ThemeKind::Light);
        assert_eq!(
            resolve_theme("high_contrast", None),
            ThemeKind::HighContrast
        );
    }

    #[test]
    fn env_wins() {
        assert_eq!(
            resolve_theme("dark", Some("high_contrast")),
            ThemeKind::HighContrast
        );
    }

    #[test]
    fn high_contrast_ignores_the_system() {
        let p = UiPrefs {
            theme: ThemeKind::HighContrast,
            follow_system: true,
            ..prefs()
        };
        let f = frame_prefs(&p, Some(egui::Theme::Dark), SceneLayout::FullFlex);
        assert_eq!(f.theme, ThemeKind::HighContrast);
        let f = frame_prefs(&p, Some(egui::Theme::Light), SceneLayout::FullFlex);
        assert_eq!(f.theme, ThemeKind::HighContrast);
    }

    #[test]
    fn following_uses_the_system_theme() {
        let p = UiPrefs {
            follow_system: true,
            ..prefs()
        };
        let f = frame_prefs(&p, Some(egui::Theme::Light), SceneLayout::FullFlex);
        assert_eq!(f.theme, ThemeKind::Light);
        let f = frame_prefs(&p, Some(egui::Theme::Dark), SceneLayout::FullFlex);
        assert_eq!(f.theme, ThemeKind::Dark);
    }

    #[test]
    fn following_without_a_system_theme_keeps_the_chosen_one() {
        let p = UiPrefs {
            theme: ThemeKind::Light,
            follow_system: true,
            ..prefs()
        };
        let f = frame_prefs(&p, None, SceneLayout::FullFlex);
        assert_eq!(f.theme, ThemeKind::Light);
    }

    #[test]
    fn not_following_ignores_the_system() {
        let f = frame_prefs(&prefs(), Some(egui::Theme::Light), SceneLayout::FullFlex);
        assert_eq!(f.theme, ThemeKind::Dark);
    }

    #[test]
    fn text_scale_follows_the_layout() {
        let p = UiPrefs {
            text_scale: 130,
            ..prefs()
        };
        assert_eq!(
            frame_prefs(&p, None, SceneLayout::Letterbox).text_scale,
            100
        );
        assert_eq!(
            frame_prefs(&p, None, SceneLayout::Shell(SidebarItem::Home)).text_scale,
            130
        );
        assert_eq!(frame_prefs(&p, None, SceneLayout::FullFlex).text_scale, 130);
    }

    #[test]
    fn the_stage_draws_light_as_dark_and_scales_text() {
        assert_eq!(stage_theme(ThemeKind::Light), ThemeKind::Dark);
        assert_eq!(stage_theme(ThemeKind::Dark), ThemeKind::Dark);
        assert_eq!(
            stage_theme(ThemeKind::HighContrast),
            ThemeKind::HighContrast
        );
        let p = UiPrefs {
            theme: ThemeKind::Light,
            text_scale: 130,
            ..prefs()
        };
        let f = frame_prefs(&p, None, SceneLayout::Stage);
        assert_eq!((f.theme, f.text_scale), (ThemeKind::Dark, 130));
        let f = frame_prefs(&p, None, SceneLayout::Letterbox);
        assert_eq!((f.theme, f.text_scale), (ThemeKind::Light, 100));
        let p = UiPrefs {
            follow_system: true,
            ..p
        };
        let f = frame_prefs(&p, Some(egui::Theme::Light), SceneLayout::Stage);
        assert_eq!(f.theme, ThemeKind::Dark);
    }

    #[test]
    fn reduce_motion_is_on_for_either_source() {
        let mut cfg = neothesia_core::config::Config::for_tests();
        assert!(!ui_prefs(&cfg, None, false).reduce_motion);
        assert!(ui_prefs(&cfg, None, true).reduce_motion);
        cfg.set_reduce_motion(true);
        assert!(ui_prefs(&cfg, None, false).reduce_motion);
        let f = frame_prefs(&ui_prefs(&cfg, None, false), None, SceneLayout::Letterbox);
        assert!(f.reduce_motion);
    }

    #[test]
    fn prefs_take_the_env_theme_over_the_saved_one() {
        let mut cfg = neothesia_core::config::Config::for_tests();
        cfg.set_ui_theme("light".into());
        assert_eq!(ui_prefs(&cfg, None, false).theme, ThemeKind::Light);
        assert_eq!(
            ui_prefs(&cfg, Some(ThemeKind::HighContrast), false).theme,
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
