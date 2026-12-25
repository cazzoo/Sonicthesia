//! The app-wide toast list, as `context.toast`. It owns the state and delegates drawing
//! and timing to the kit ([`crate::ui::kit::toast`]).

pub use crate::ui::kit::toast::ToastKind;
use crate::ui::kit::toast::Toasts;

pub struct ToastManager {
    toasts: Toasts,
}

#[allow(dead_code)] // the kinds and actions are used by later batches
impl ToastManager {
    pub fn new() -> Self {
        Self {
            toasts: Toasts::default(),
        }
    }

    /// An Info toast.
    pub fn show(&mut self, message: impl Into<String>) {
        self.toasts.show(ToastKind::Info, message);
    }

    pub fn success(&mut self, message: impl Into<String>) {
        self.toasts.show(ToastKind::Success, message);
    }

    pub fn warning(&mut self, message: impl Into<String>) {
        self.toasts.show(ToastKind::Warning, message);
    }

    /// Stays until closed.
    pub fn error(&mut self, message: impl Into<String>) {
        self.toasts.show(ToastKind::Error, message);
    }

    pub fn show_with_action(
        &mut self,
        kind: ToastKind,
        message: impl Into<String>,
        action_label: &'static str,
        action_key: &'static str,
    ) {
        self.toasts
            .show_with_action(kind, message, action_label, action_key);
    }

    /// The action keys pressed since the last call.
    pub fn take_actions(&mut self) -> Vec<&'static str> {
        self.toasts.take_actions()
    }

    /// Expire, then draw (expiry runs here, on the kit clock, because the update path is
    /// outside the kit frame). Call inside the kit frame, after the scene.
    pub fn render(&mut self) {
        self.toasts.render();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::{self, FrameInput};

    #[test]
    fn existing_show_api_still_works() {
        let mut m = ToastManager::new();
        m.show("hello");
        kit::begin_frame_with(FrameInput {
            now: 1.0,
            ..FrameInput::default()
        });
        m.render();
        kit::end_frame();
        assert_eq!(m.toasts.len(), 1);
        kit::begin_frame_with(FrameInput {
            now: 6.0,
            ..FrameInput::default()
        });
        m.render();
        kit::end_frame();
        // Expiry fades out first (180 ms), then the toast is gone.
        kit::begin_frame_with(FrameInput {
            now: 6.5,
            ..FrameInput::default()
        });
        m.render();
        kit::end_frame();
        assert_eq!(m.toasts.len(), 0);
        m.error("e");
        m.success("s");
        m.warning("w");
        assert_eq!(m.toasts.len(), 3);
        assert!(m.take_actions().is_empty());
    }
}
