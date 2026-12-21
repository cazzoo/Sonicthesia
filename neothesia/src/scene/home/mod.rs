//! Home: the start page and the root of the history. A placeholder until the Home cards land.

use std::time::Duration;

use crate::context::Context;
use crate::gfx::draw_styled;
use crate::nav::Route;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::ui::shell::SidebarItem;
use crate::ui::theme::{c, theme};
use crate::NeothesiaEvent;
use neothesia_core::design::studio::{TextStyle, space};

pub struct HomeScene;

impl HomeScene {
    pub fn new() -> Self {
        Self
    }
}

impl PlyScene for HomeScene {
    fn update(&mut self, _ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        None
    }

    fn render(&mut self, _ctx: &mut Context) {
        draw_styled("Home", space::PAGE_X, space::PAGE_TOP, TextStyle::H1, c(theme().text));
    }

    fn route(&self) -> Option<Route> {
        Some(Route::Home)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Home)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_a_shell_page_and_the_history_root() {
        let s = HomeScene::new();
        assert_eq!(s.layout(), SceneLayout::Shell(SidebarItem::Home));
        assert!(matches!(s.route(), Some(Route::Home)));
    }
}
