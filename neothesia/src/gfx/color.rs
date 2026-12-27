/// An RGBA colour with 0–1 channels (not premultiplied).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::new(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }

    /// `0xRRGGBB`, opaque.
    pub const fn from_hex(hex: u32) -> Self {
        Self::from_rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
    }

    /// The egui colour, with its alpha scaled by the active [`with_opacity`].
    pub fn to_egui(self) -> egui::Color32 {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        egui::Color32::from_rgba_unmultiplied(
            c(self.r),
            c(self.g),
            c(self.b),
            c(self.a * opacity()),
        )
    }
}

thread_local! {
    static OPACITY: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
}

/// The opacity multiplier in force (1 outside [`with_opacity`]).
pub fn opacity() -> f32 {
    OPACITY.with(|o| o.get())
}

/// Run `f` with every rect, shape, line and text it draws at `alpha` times its own alpha.
/// Calls nest by multiplying; the previous value is restored on exit.
pub fn with_opacity<R>(alpha: f32, f: impl FnOnce() -> R) -> R {
    struct Restore(f32);
    impl Drop for Restore {
        fn drop(&mut self) {
            OPACITY.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(OPACITY.with(|o| o.replace(o.get() * alpha.clamp(0.0, 1.0))));
    f()
}

impl From<neothesia_core::design::studio::Rgba> for Color {
    fn from(c: neothesia_core::design::studio::Rgba) -> Self {
        Self::from_rgba(c.r, c.g, c.b, c.a)
    }
}

pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const YELLOW: Color = Color::new(0.99, 0.98, 0.0, 1.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_from_rgba() {
        use neothesia_core::design::studio::Rgba;
        let c = Color::from(Rgba::hex(0xF2A93B));
        assert_eq!(
            (c.r, c.g, c.b, c.a),
            (242.0 / 255.0, 169.0 / 255.0, 59.0 / 255.0, 1.0)
        );
    }

    #[test]
    fn hex_and_bytes() {
        assert_eq!(
            Color::from_hex(0xff8000),
            Color::from_rgba(255, 128, 0, 255)
        );
        assert_eq!(
            Color::new(1.0, 0.5, 0.0, 0.5).to_egui(),
            egui::Color32::from_rgba_unmultiplied(255, 128, 0, 128)
        );
        assert_eq!(
            Color::new(2.0, -1.0, 0.0, 1.0).to_egui(),
            egui::Color32::RED
        );
    }
}
