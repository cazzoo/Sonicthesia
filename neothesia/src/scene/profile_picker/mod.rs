//! "Who's playing?": the screen the app starts on when there are several players. It runs
//! without the app: no devices, no audio, and nothing is written until a player is chosen.

pub mod data;
pub mod view;

use neothesia_core::config::Config;

use crate::profiles::{Players, ProfileRequest};
use crate::scene::ply_scene::SceneLayout;
use crate::ui::theme::{FramePrefs, UiPrefs, frame_prefs, ui_prefs};
use crate::ui::toast::ToastManager;

use data::PickerState;
use view::{PickerChoice, PickerUi};

pub struct Picker {
    state: PickerState,
    ui: PickerUi,
    /// The last used player's preferences, read once.
    prefs: UiPrefs,
    /// Why a player could not be chosen.
    pub toast: ToastManager,
    /// A choice made in `render`, for the app to carry out after the frame.
    pub request: Option<ProfileRequest>,
}

impl Picker {
    /// The picker for `players`. The active profile folder must be the last used player's.
    pub fn new(players: &Players) -> Self {
        let (theme_env, reduce_motion_env) = crate::ui::theme::env_overrides();
        Self::with_prefs(
            players,
            ui_prefs(&Config::read_only(), theme_env, reduce_motion_env),
        )
    }

    fn with_prefs(players: &Players, prefs: UiPrefs) -> Self {
        Self {
            state: PickerState::new(players),
            ui: PickerUi::default(),
            prefs,
            toast: ToastManager::new(),
            request: None,
        }
    }

    pub fn frame_prefs(&self, system: Option<egui::Theme>) -> FramePrefs {
        frame_prefs(&self.prefs, system, SceneLayout::FullFlex)
    }

    /// Draw the screen `width` wide, then its toasts. Call inside the kit frame.
    pub fn render(&mut self, width: f32) {
        match view::draw(&mut self.state, &mut self.ui, width) {
            Some(PickerChoice::Play(id)) => self.request = Some(ProfileRequest::Switch(id)),
            Some(PickerChoice::Create { name, kids }) => {
                self.request = Some(ProfileRequest::Create { name, kids })
            }
            None => {}
        }
        crate::ui::kit::draw_deferred_tooltips();
        self.toast.render();
    }
}
