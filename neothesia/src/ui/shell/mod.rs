//! The app shell: the sidebar and the content rect that shell scenes draw into.

mod sidebar;
pub mod switcher;
pub mod transition;

use std::cell::Cell;

use devices::{DeviceInfo, DeviceKind, DeviceSettings};
use neothesia_core::design::studio::size;

use crate::ui::layout::Rect;

#[cfg(test)]
pub(crate) use sidebar::item_rect;
#[cfg(test)]
pub(crate) use sidebar::switch_rect;
pub use sidebar::{sidebar, switch_id};

/// What a sidebar click hit: a nav item, or the keyboard card (which opens Settings on Devices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarHit {
    Item(SidebarItem),
    DeviceCard,
    /// The switch button beside the player's name (two players or more).
    SwitchPlayer,
}

/// A sidebar destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarItem {
    Home,
    Library,
    Learn,
    Create,
    Community,
    Profile,
    Settings,
}

impl SidebarItem {
    /// The route this item opens.
    #[allow(dead_code)] // the pages that map a route back to its item adopt it in later batches
    pub fn route(self) -> crate::nav::Route {
        use crate::nav::Route;
        match self {
            SidebarItem::Home => Route::Home,
            SidebarItem::Library => Route::Library,
            SidebarItem::Learn => Route::Practice,
            SidebarItem::Create => Route::Create,
            SidebarItem::Community => Route::Community,
            SidebarItem::Profile => Route::Profile,
            SidebarItem::Settings => Route::Settings,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SidebarItem::Home => "Home",
            SidebarItem::Library => "Library",
            SidebarItem::Learn => "Learn",
            SidebarItem::Create => "Create",
            SidebarItem::Community => "Community",
            SidebarItem::Profile => "Profile",
            SidebarItem::Settings => "Settings",
        }
    }

    /// What a click on this item opens.
    pub fn event(self) -> crate::NeothesiaEvent {
        use crate::NeothesiaEvent as E;
        match self {
            SidebarItem::Home => E::ShowHome,
            SidebarItem::Library => E::ShowSongLibrary(None),
            SidebarItem::Learn => E::StartPractice,
            SidebarItem::Create => E::ShowCreate { open: None },
            SidebarItem::Community => E::ShowCommunity,
            SidebarItem::Profile => E::ShowProfile,
            SidebarItem::Settings => E::ShowSettings,
        }
    }
}

/// Where the sidebar and the page content go on the virtual canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellLayout {
    pub sidebar: Rect,
    pub content: Rect,
    /// The icon-only sidebar.
    pub rail: bool,
}

/// The shell layout for a canvas `virtual_w` wide (and the fixed virtual height).
pub fn shell_layout(virtual_w: f32) -> ShellLayout {
    let rail = virtual_w < size::RAIL_BELOW_WIDTH;
    let side_w = if rail {
        size::SIDEBAR_RAIL
    } else {
        size::SIDEBAR
    };
    let h = crate::gfx::VIRTUAL_H;
    ShellLayout {
        sidebar: Rect::new(0.0, 0.0, side_w, h),
        content: Rect::new(side_w, 0.0, (virtual_w - side_w).max(0.0), h),
        rail,
    }
}

thread_local! {
    static CONTENT: Cell<Option<Rect>> = const { Cell::new(None) };
    static NAV_LOCKED: Cell<bool> = const { Cell::new(false) };
}

/// Lock the sidebar navigation (a take is running): its items draw disabled and ignore clicks.
/// `app.rs` clears it whenever the scene changes.
pub fn set_nav_locked(locked: bool) {
    NAV_LOCKED.with(|l| l.set(locked));
}

pub fn nav_locked() -> bool {
    NAV_LOCKED.with(|l| l.get())
}

/// Set by `app.rs` before the scene renders: the shell's content rect, or `None` for scenes
/// outside the shell.
pub fn set_content_rect(rect: Option<Rect>) {
    CONTENT.with(|c| c.set(rect));
}

/// Where a scene draws its page: the shell's content area, or the whole canvas outside the shell.
pub fn content_rect() -> Rect {
    CONTENT.with(|c| c.get()).unwrap_or_else(|| {
        let (w, h) = crate::gfx::virtual_size();
        Rect::new(0.0, 0.0, w, h)
    })
}

/// The keyboard card of the sidebar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceStatus {
    pub name: String,
    pub detail: String,
    pub connected: bool,
}

impl DeviceStatus {
    pub fn none() -> Self {
        Self {
            name: "No keyboard".into(),
            detail: "Connect in Settings".into(),
            connected: false,
        }
    }
}

/// The first enabled, connected device, otherwise the "No keyboard" card.
pub fn device_status(devices: &[(DeviceInfo, DeviceSettings, bool)]) -> DeviceStatus {
    devices
        .iter()
        .find(|(_, settings, connected)| settings.enabled && *connected)
        .map(|(info, _, _)| DeviceStatus {
            name: info.name.clone(),
            detail: match info.kind {
                DeviceKind::Microphone => "Microphone \u{b7} ready",
                _ => "MIDI \u{b7} ready",
            }
            .into(),
            connected: true,
        })
        .unwrap_or_else(DeviceStatus::none)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::Players;
    use crate::ui::kit::FrameInput;
    use crate::ui::kit::testing::*;
    use devices::{Capabilities, DeviceId};

    #[test]
    fn every_sidebar_item_opens_its_page() {
        use crate::NeothesiaEvent as E;
        assert!(matches!(SidebarItem::Home.event(), E::ShowHome));
        assert!(matches!(
            SidebarItem::Library.event(),
            E::ShowSongLibrary(None)
        ));
        assert!(matches!(SidebarItem::Learn.event(), E::StartPractice));
        assert!(matches!(
            SidebarItem::Create.event(),
            E::ShowCreate { open: None }
        ));
        assert!(matches!(SidebarItem::Community.event(), E::ShowCommunity));
        assert!(matches!(SidebarItem::Profile.event(), E::ShowProfile));
        assert!(matches!(SidebarItem::Settings.event(), E::ShowSettings));
    }

    fn dev(name: &str, enabled: bool, connected: bool) -> (DeviceInfo, DeviceSettings, bool) {
        (
            DeviceInfo {
                id: DeviceId(name.into()),
                name: name.into(),
                kind: DeviceKind::Midi,
                capabilities: Capabilities {
                    lights: false,
                    pressure: false,
                },
            },
            DeviceSettings {
                enabled,
                game_sound: true,
            },
            connected,
        )
    }

    #[test]
    fn expanded_layout_at_1920() {
        let l = shell_layout(1920.0);
        assert!(!l.rail);
        assert_eq!(
            (l.sidebar.w, l.content.x, l.content.w),
            (300.0, 300.0, 1620.0)
        );
    }

    #[test]
    fn rail_below_1600() {
        let l = shell_layout(1599.0);
        assert!(l.rail);
        assert_eq!(l.sidebar.w, 104.0);
        assert!(!shell_layout(1600.0).rail);
    }

    #[test]
    fn content_width_at_2560() {
        assert_eq!(shell_layout(2560.0).content.w, 2260.0);
    }

    #[test]
    fn content_rect_defaults_to_the_canvas_and_follows_the_setter() {
        set_content_rect(None);
        let (w, h) = crate::gfx::virtual_size();
        assert_eq!(content_rect(), Rect::new(0.0, 0.0, w, h));
        let l = shell_layout(1920.0);
        set_content_rect(Some(l.content));
        assert_eq!(content_rect(), l.content);
        set_content_rect(None);
    }

    #[test]
    fn device_status_picks_first_enabled_connected() {
        let none = device_status(&[dev("A", false, true), dev("B", true, false)]);
        assert_eq!(none, DeviceStatus::none());
        let s = device_status(&[dev("A", false, true), dev("Digital Piano", true, true)]);
        assert!(s.connected);
        assert_eq!(s.name, "Digital Piano");
    }

    #[test]
    fn library_click_returns_library() {
        let layout = shell_layout(1920.0);
        let device = DeviceStatus::none();
        let mut click = None;
        // Library is the second item: find its centre through the same layout the painter uses.
        let r = sidebar::item_rect(&layout, SidebarItem::Library);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        frame(FrameInput::default(), || {
            sidebar(&layout, SidebarItem::Home, &device, &Default::default());
        });
        frame(press(x, y), || {
            sidebar(&layout, SidebarItem::Home, &device, &Default::default());
        });
        frame(release(x, y), || {
            click = sidebar(&layout, SidebarItem::Home, &device, &Default::default())
        });
        assert_eq!(click, Some(SidebarHit::Item(SidebarItem::Library)));
    }

    #[test]
    fn a_locked_nav_ignores_clicks_and_unlocks() {
        let layout = shell_layout(1920.0);
        let device = DeviceStatus::none();
        let r = sidebar::item_rect(&layout, SidebarItem::Library);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let click = |locked: bool| {
            crate::ui::kit::reset();
            set_nav_locked(locked);
            let mut click = None;
            frame(FrameInput::default(), || {
                sidebar(&layout, SidebarItem::Home, &device, &Default::default());
            });
            frame(press(x, y), || {
                sidebar(&layout, SidebarItem::Home, &device, &Default::default());
            });
            frame(release(x, y), || {
                click = sidebar(&layout, SidebarItem::Home, &device, &Default::default())
            });
            click
        };
        assert!(!nav_locked());
        assert_eq!(click(true), None);
        assert!(nav_locked());
        // The keyboard card is part of the nav: Settings stays shut too.
        assert_eq!(click(false), Some(SidebarHit::Item(SidebarItem::Library)));
        set_nav_locked(false);
    }

    #[test]
    fn device_card_click_is_reported_as_the_card() {
        let layout = shell_layout(1920.0);
        let device = DeviceStatus::none();
        let r = sidebar::device_rect(&layout, &device);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mut click = None;
        frame(FrameInput::default(), || {
            sidebar(&layout, SidebarItem::Home, &device, &Default::default());
        });
        frame(press(x, y), || {
            sidebar(&layout, SidebarItem::Home, &device, &Default::default());
        });
        frame(release(x, y), || {
            click = sidebar(&layout, SidebarItem::Home, &device, &Default::default())
        });
        assert_eq!(click, Some(SidebarHit::DeviceCard));
    }

    #[test]
    fn rail_items_are_72_by_56_and_centred() {
        let layout = shell_layout(1440.0);
        let r = sidebar::item_rect(&layout, SidebarItem::Library);
        assert_eq!((r.w, r.h), (72.0, 56.0));
        assert_eq!(r.x + r.w / 2.0, layout.sidebar.w / 2.0);
    }

    fn status(name: &str, detail: &str) -> DeviceStatus {
        DeviceStatus {
            name: name.into(),
            detail: detail.into(),
            connected: true,
        }
    }

    fn drawn_sidebar(
        pct: u16,
        layout: &ShellLayout,
        device: &DeviceStatus,
    ) -> Vec<crate::gfx::record::Drawn> {
        drawn_at_scale(pct, || {
            sidebar(layout, SidebarItem::Home, device, &Default::default());
        })
    }

    fn tall_layout(h: f32) -> ShellLayout {
        ShellLayout {
            sidebar: Rect::new(0.0, 0.0, 300.0, h),
            content: Rect::new(300.0, 0.0, 1620.0, h),
            rail: false,
        }
    }

    #[test]
    fn device_card_shows_a_short_name_and_detail_in_full_at_every_size() {
        let layout = shell_layout(1920.0);
        let device = status("Digital Piano", "USB MIDI \u{b7} ready");
        for pct in [100, 115, 130] {
            let texts = drawn_sidebar(pct, &layout, &device);
            let card = texts
                .iter()
                .filter(|t| t.y > 600.0 && t.x > 40.0)
                .collect::<Vec<_>>();
            let shown: String = card
                .iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            assert!(!shown.contains('\u{2026}'), "{pct}%: {shown}");
            for word in ["Digital", "Piano", "USB", "MIDI", "ready"] {
                assert!(shown.contains(word), "{pct}%: {word} missing in {shown}");
            }
            assert!(
                texts_cut(&texts, &[]).is_empty(),
                "{pct}%: {:?}",
                texts_cut(&texts, &[])
            );
        }
    }

    #[test]
    fn a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis() {
        let layout = shell_layout(1920.0);
        let name = "Generic Professional Stage Keyboard Workstation Model 8800 MK2";
        assert_eq!(name.len(), 62);
        let device = status(name, "MIDI \u{b7} ready");
        let (lines, _) = sidebar::device_lines(&device, 154.0);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[1].ends_with('\u{2026}'), "{lines:?}");
        let rect = |pct| {
            neothesia_core::design::studio::with_text_scale(pct, || {
                sidebar::device_rect(&layout, &device)
            })
        };
        assert!(rect(130).h > rect(100).h);
        for pct in [100, 115, 130] {
            let texts = drawn_sidebar(pct, &layout, &device);
            let r = neothesia_core::design::studio::with_text_scale(pct, || {
                sidebar::device_rect(&layout, &device)
            });
            let inside: Vec<_> = texts
                .iter()
                .filter(|t| t.x > r.x + 40.0 && t.y >= r.y && t.y < r.bottom())
                .collect();
            assert!(
                inside.iter().any(|t| t.text.ends_with('\u{2026}')),
                "{pct}%"
            );
            assert_no_problems("device card", texts_crossing(&texts, &[("card", r)]));
        }
    }

    #[test]
    fn the_card_keeps_its_bottom_and_never_reaches_the_nav_at_130() {
        let tall = tall_layout(900.0);
        let layout = shell_layout(1920.0);
        let name = "Generic Professional Stage Keyboard Workstation Model 8800 MK2";
        let device = status(
            name,
            "A very long detail line that has no break at all in it",
        );
        let at = |pct, l: &ShellLayout, d: &DeviceStatus| {
            neothesia_core::design::studio::with_text_scale(pct, || sidebar::device_rect(l, d))
        };
        for l in [&layout, &tall] {
            let before = at(100, l, &device);
            let after = at(130, l, &device);
            assert_eq!(before.bottom(), after.bottom(), "the card grows upward");
            let community = neothesia_core::design::studio::with_text_scale(130, || {
                sidebar::item_rect(l, SidebarItem::Community)
            });
            assert!(
                after.y > community.bottom(),
                "card {after:?} reaches Community {community:?}"
            );
        }
    }

    #[test]
    fn the_device_card_is_unchanged_at_100() {
        let layout = shell_layout(1920.0);
        let r = sidebar::device_rect(&layout, &status("Digital Piano", "USB MIDI \u{b7} ready"));
        assert_eq!(r.h, 76.0);
        let none = sidebar::device_rect(&layout, &DeviceStatus::none());
        assert_eq!(none.h, 76.0);
    }

    #[test]
    fn a_click_on_a_grown_device_card_hits_it_at_130() {
        let layout = shell_layout(1920.0);
        let device = status(
            "Generic Professional Stage Keyboard Workstation Model 8800 MK2",
            "MIDI \u{b7} ready",
        );
        neothesia_core::design::studio::with_text_scale(130, || {
            crate::ui::kit::reset();
            let r = sidebar::device_rect(&layout, &device);
            assert!(r.h > 76.0);
            // The top edge of the grown card, which the old fixed rect did not cover.
            let (x, y) = (r.x + r.w / 2.0, r.y + 4.0);
            let mut click = None;
            frame(FrameInput::default(), || {
                sidebar(&layout, SidebarItem::Home, &device, &Default::default());
            });
            frame(press(x, y), || {
                sidebar(&layout, SidebarItem::Home, &device, &Default::default());
            });
            frame(release(x, y), || {
                click = sidebar(&layout, SidebarItem::Home, &device, &Default::default())
            });
            assert_eq!(click, Some(SidebarHit::DeviceCard));
        });
    }

    #[test]
    fn the_wordmark_clears_the_sidebar_edge_at_every_size() {
        for pct in [100, 115, 130] {
            neothesia_core::design::studio::with_text_scale(pct, || {
                let layout = shell_layout(1920.0);
                let right = sidebar::logo_right(&layout);
                assert!(
                    right <= layout.sidebar.w - 20.0 + 0.01,
                    "{pct}%: ends at {right}"
                );
                let texts = drawn_sidebar(pct, &layout, &DeviceStatus::none());
                let word = texts.iter().find(|t| t.text == "Sonicthesia").unwrap();
                assert!(
                    word.x + word.w <= layout.sidebar.w - 20.0 + 0.01,
                    "{pct}%: drawn to {}",
                    word.x + word.w
                );
            });
        }
        // At 100 % nothing moves: the mark sits 16 px in and the word 14 px after it.
        let texts = drawn_sidebar(100, &shell_layout(1920.0), &DeviceStatus::none());
        assert_eq!(
            texts.iter().find(|t| t.text == "Sonicthesia").unwrap().x,
            20.0 + 16.0 + 32.0 + 14.0
        );
    }

    fn players(n: usize) -> Players {
        Players {
            list: ["Default", "Alex", "Noa"][..n]
                .iter()
                .enumerate()
                .map(|(i, name)| crate::profiles::PlayerCard {
                    id: format!("p{i}"),
                    name: name.to_string(),
                    level: None,
                    kids: false,
                })
                .collect(),
            active: format!("p{}", n.saturating_sub(1).min(1)),
        }
    }

    fn click_at(layout: &ShellLayout, p: &Players, r: Rect) -> Option<SidebarHit> {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let device = DeviceStatus::none();
        crate::ui::kit::reset();
        let mut click = None;
        for input in [FrameInput::default(), press(x, y), release(x, y)] {
            frame(input, || {
                click = sidebar(layout, SidebarItem::Home, &device, p)
            });
        }
        click
    }

    #[test]
    fn one_player_leaves_the_sidebar_as_it_was() {
        for width in [1440.0, 1920.0] {
            let layout = shell_layout(width);
            let drawn = |p: &Players| {
                drawn_at_scale(100, || {
                    sidebar(&layout, SidebarItem::Home, &DeviceStatus::none(), p);
                })
                .into_iter()
                .map(|t| (t.text, t.x, t.y))
                .collect::<Vec<_>>()
            };
            assert_eq!(drawn(&players(1)), drawn(&Players::default()));
            assert_eq!(
                drawn(&players(1)).iter().any(|t| t.0 == "Profile"),
                width > 1600.0
            );
            let profile = sidebar::item_rect(&layout, SidebarItem::Profile);
            assert_eq!(
                click_at(&layout, &players(1), profile),
                Some(SidebarHit::Item(SidebarItem::Profile))
            );
        }
    }

    #[test]
    fn with_two_players_the_name_opens_profile_and_the_button_switches() {
        for width in [1440.0, 1920.0] {
            let layout = shell_layout(width);
            let p = players(3);
            let (item, button) = sidebar::player_rects(&layout);
            assert!(button.w >= 44.0 && button.h >= 44.0);
            assert!(
                item.right() <= layout.sidebar.right() && button.right() <= layout.sidebar.right()
            );
            if layout.rail {
                assert!(button.y >= item.bottom(), "under the avatar");
            } else {
                assert!(button.x >= item.right(), "beside the name");
            }
            let card = sidebar::device_rect_above(&layout, &DeviceStatus::none(), item.y);
            assert!(card.bottom() < item.y);
            assert_eq!(
                click_at(&layout, &p, item),
                Some(SidebarHit::Item(SidebarItem::Profile))
            );
            assert_eq!(
                click_at(&layout, &p, button),
                Some(SidebarHit::SwitchPlayer)
            );
            set_nav_locked(true);
            assert_eq!(click_at(&layout, &p, button), None);
            assert_eq!(click_at(&layout, &p, item), None);
            set_nav_locked(false);
        }
    }

    #[test]
    fn a_long_player_name_is_cut_short_of_the_switch_button() {
        let long = "Alex Noa Sam Charlie Robin Camille Alex ";
        let layout = shell_layout(1920.0);
        let mut p = players(2);
        p.list[1].name = long.into();
        for pct in [100, 115, 130] {
            let texts = drawn_at_scale(pct, || {
                sidebar(&layout, SidebarItem::Home, &DeviceStatus::none(), &p);
            });
            let (item, button) = sidebar::player_rects(&layout);
            assert_no_problems(
                "player row",
                texts_crossing(&texts, &[("name", item), ("switch", button)]),
            );
            assert!(
                texts
                    .iter()
                    .any(|t| t.y >= item.y && t.text.starts_with("Alex Noa"))
            );
        }
    }
}
