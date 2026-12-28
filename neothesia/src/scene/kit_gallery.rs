//! Dev-only scene that shows the Kit gallery. Reachable only with `SONICTHESIA_DEV_KIT=1`.

use std::time::Duration;

use neothesia_core::design::studio::ThemeKind;

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::gfx::{self, KeyCode};
use crate::scene::PlyScene;
use crate::ui::kit::gallery::{GalleryPage, draw_gallery};
use crate::ui::layout::Rect;
use crate::ui::theme::theme_kind;
use crate::virtual_resolution::{vh, vw};

pub struct KitGalleryScene {
    page: usize,
}

impl KitGalleryScene {
    pub fn new() -> Self {
        Self { page: 0 }
    }
}

fn next_theme(k: ThemeKind) -> ThemeKind {
    match k {
        ThemeKind::Dark => ThemeKind::Light,
        ThemeKind::Light => ThemeKind::HighContrast,
        ThemeKind::HighContrast => ThemeKind::Dark,
    }
}

impl PlyScene for KitGalleryScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        // The code editor on the gallery's last page takes the letter and page keys.
        if crate::ui::kit::focus::text_focused() {
            return None;
        }
        let n = GalleryPage::ALL.len();
        if gfx::is_key_pressed(KeyCode::PageDown) {
            self.page = (self.page + 1) % n;
        }
        if gfx::is_key_pressed(KeyCode::PageUp) {
            self.page = (self.page + n - 1) % n;
        }
        if gfx::is_key_pressed(KeyCode::T) {
            // The per-frame preferences would undo a direct change, so override the session theme.
            ctx.theme_env = Some(next_theme(theme_kind()));
        }
        if gfx::is_key_pressed(KeyCode::Escape) {
            return Some(NeothesiaEvent::Back);
        }
        None
    }

    fn render(&mut self, _ctx: &mut Context) {
        draw_gallery(GalleryPage::ALL[self.page], Rect::new(0.0, 0.0, vw(), vh()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_cycles_dark_light_high_contrast() {
        assert_eq!(next_theme(ThemeKind::Dark), ThemeKind::Light);
        assert_eq!(next_theme(ThemeKind::Light), ThemeKind::HighContrast);
        assert_eq!(next_theme(ThemeKind::HighContrast), ThemeKind::Dark);
    }
}
