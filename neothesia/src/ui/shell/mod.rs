//! The app shell: the sidebar and the content rect that shell scenes draw into.

mod sidebar;
pub mod transition;

use std::cell::Cell;

use devices::{DeviceInfo, DeviceKind, DeviceSettings};
use neothesia_core::design::studio::size;

use crate::ui::layout::Rect;

pub use sidebar::sidebar;
#[cfg(test)]
pub(crate) use sidebar::item_rect;

/// What a sidebar click hit: a nav item, or the keyboard card (which opens Settings on Devices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarHit {
    Item(SidebarItem),
    DeviceCard,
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
    use crate::ui::kit::FrameInput;
    use crate::ui::kit::testing::*;
    use devices::{Capabilities, DeviceId};

    #[test]
    fn every_sidebar_item_opens_its_page() {
        use crate::NeothesiaEvent as E;
        assert!(matches!(SidebarItem::Home.event(), E::ShowHome));
        assert!(matches!(SidebarItem::Library.event(), E::ShowSongLibrary(None)));
        assert!(matches!(SidebarItem::Learn.event(), E::StartPractice));
        assert!(matches!(SidebarItem::Create.event(), E::ShowCreate { open: None }));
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
            sidebar(&layout, SidebarItem::Home, &device);
        });
        frame(press(x, y), || {
            sidebar(&layout, SidebarItem::Home, &device);
        });
        frame(release(x, y), || {
            click = sidebar(&layout, SidebarItem::Home, &device)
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
                sidebar(&layout, SidebarItem::Home, &device);
            });
            frame(press(x, y), || {
                sidebar(&layout, SidebarItem::Home, &device);
            });
            frame(release(x, y), || {
                click = sidebar(&layout, SidebarItem::Home, &device)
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
        let r = sidebar::device_rect(&layout);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mut click = None;
        frame(FrameInput::default(), || {
            sidebar(&layout, SidebarItem::Home, &device);
        });
        frame(press(x, y), || {
            sidebar(&layout, SidebarItem::Home, &device);
        });
        frame(release(x, y), || {
            click = sidebar(&layout, SidebarItem::Home, &device)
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

    #[test]
    fn long_device_name_ends_in_an_ellipsis() {
        let shown =
            sidebar::fit_device_name("A Very Long Digital Piano Name That Cannot Fit", 120.0);
        assert!(shown.ends_with('\u{2026}'));
        assert_eq!(sidebar::fit_device_name("Piano", 120.0), "Piano");
    }
}
