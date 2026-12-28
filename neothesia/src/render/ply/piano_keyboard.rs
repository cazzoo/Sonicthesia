//! Enhanced piano keyboard renderer for PLY mode
//!
//! Provides an interactive, animated piano keyboard with:
//! - Visual feedback on key press
//! - Mouse click and drag support
//! - Responsive sizing and positioning
//! - Theme/style customization
//! - Keyboard input synchronization

use crate::gfx::prelude::*;
use crate::gfx::{
    ACCIDENTAL_W, draw_accidental, draw_note_name, draw_styled_centred, note_name_width, text_width,
};
use crate::note_style::{Accidental, NoteStyle, hand_or_split, ink_on, takes_dark_ink};
use crate::render::note_view::KeySpan;
use crate::scene::play_hud::feedback::LABEL_GAP;
use crate::ui::layout::Rect;
use crate::virtual_resolution::{vh, vw};
use midi_file::Hand;
use neothesia_core::config::{Config, KeyNames, NoteColours};
use neothesia_core::design::studio::{DARK, TextStyle};
use piano_layout::KeyboardLayout;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Space between a white key's bottom and the baseline of its name.
const NAME_BOTTOM: f32 = 10.0;
/// The same on a black key, for the lower of its two lines.
const BLACK_NAME_BOTTOM: f32 = 8.0;
/// Distance between the two lines of a black key's name.
const BLACK_NAME_LINE: f32 = 18.0;

/// What the keys can carry, given their width: see [`PianoKeyboardRenderer::name_plan`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NamePlan {
    white: WhiteNames,
    black: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WhiteNames {
    None,
    /// Every white key.
    All,
    /// The C keys, with the octave number ("C4").
    CWithOctave,
    /// The C keys alone, on keys too narrow for more.
    C,
}

/// Input source for key press events
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputSource {
    Mouse,
    Keyboard,
    Midi,
    Gamepad,
    /// The game playing a note: the key moves, but the player is not holding it.
    Song,
}

/// Color configuration for a single note
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NoteColor {
    /// Normal state color (RGB)
    pub normal: (u8, u8, u8),
    /// Pressed state color (RGB)
    pub pressed: (u8, u8, u8),
    /// Glow color (RGB) - optional, defaults to pressed color
    #[serde(default)]
    pub glow: Option<(u8, u8, u8)>,
    /// Glow intensity multiplier (0.0 - 2.0)
    #[serde(default = "default_glow_intensity")]
    pub glow_intensity: f32,
}

fn default_glow_intensity() -> f32 {
    1.0
}

impl Default for NoteColor {
    fn default() -> Self {
        Self {
            normal: (255, 255, 255),
            pressed: (100, 200, 255),
            glow: None,
            glow_intensity: 1.0,
        }
    }
}

impl NoteColor {
    /// Get the effective glow color (pressed color or custom)
    pub fn glow_color(&self) -> (u8, u8, u8) {
        self.glow.unwrap_or(self.pressed)
    }
}

/// Global theme settings that apply to all keys
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeSettings {
    /// Border color for all keys
    #[serde(default)]
    pub border_color: (u8, u8, u8),

    /// Rounded corner radius
    #[serde(default = "default_corner_radius")]
    pub corner_radius: f32,

    /// 2.5D effect depth (0.0 = flat, higher = more depth)
    #[serde(default = "default_depth_2d5")]
    pub depth_2d5: f32,

    /// Whether to use per-note colors or fall back to simple white/black
    #[serde(default = "default_use_per_note_colors")]
    pub use_per_note_colors: bool,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            border_color: (0, 0, 0),
            corner_radius: 4.0,
            depth_2d5: 3.0,
            use_per_note_colors: true,
        }
    }
}

fn default_corner_radius() -> f32 {
    4.0
}
fn default_depth_2d5() -> f32 {
    3.0
}
fn default_use_per_note_colors() -> bool {
    true
}

/// Theme colors for all 12 notes in an octave
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OctaveTheme {
    /// Colors for each note in the octave (0=C, 1=C#, ..., 11=B)
    #[serde(default)]
    pub notes: [NoteColor; 12],

    /// Global theme settings
    #[serde(default)]
    pub settings: ThemeSettings,
}

impl Default for OctaveTheme {
    fn default() -> Self {
        Self {
            notes: Self::default_notes(),
            settings: ThemeSettings::default(),
        }
    }
}

impl OctaveTheme {
    /// Create default note colors (white/black key pattern)
    fn default_notes() -> [NoteColor; 12] {
        // White keys: C, D, E, F, G, A, B (indices 0, 2, 4, 5, 7, 9, 11)
        // Black keys: C#, D#, F#, G#, A# (indices 1, 3, 6, 8, 10)
        let white = NoteColor {
            normal: (255, 255, 255),
            pressed: (76, 175, 80),
            glow: None,
            glow_intensity: 1.0,
        };
        let black = NoteColor {
            normal: (26, 26, 26),
            pressed: (46, 125, 50),
            glow: None,
            glow_intensity: 1.0,
        };

        let is_sharp = [
            false, true, false, true, false, false, true, false, true, false, true, false,
        ];
        is_sharp.map(|sharp| if sharp { black.clone() } else { white.clone() })
    }

    /// Get color for a specific note (0-11)
    pub fn note_color(&self, note_index: usize) -> &NoteColor {
        &self.notes[note_index % 12]
    }
}

/// Theme style variants
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ThemeVariant {
    /// Classic piano appearance
    Classic,
    /// Modern with vibrant colors
    Modern,
    /// Flat design without 3D effects
    Flat,
    /// Enhanced 2.5D depth effect
    Depth2D5,
}

impl Default for ThemeVariant {
    fn default() -> Self {
        Self::Modern
    }
}

/// A complete keyboard theme
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyboardTheme {
    /// Theme name
    pub name: String,

    /// Per-octave color scheme
    pub octave_theme: OctaveTheme,

    /// Theme variant for different styles
    #[serde(default)]
    pub variant: ThemeVariant,
}

/// Theme name enum for predefined themes
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ThemeName {
    Classic,
    Modern,
    Rainbow,
    Neon,
    Pastel,
}

impl ThemeName {
    /// Get the theme name as a string
    pub fn as_str(&self) -> &str {
        match self {
            ThemeName::Classic => "Classic",
            ThemeName::Modern => "Modern",
            ThemeName::Rainbow => "Rainbow",
            ThemeName::Neon => "Neon",
            ThemeName::Pastel => "Pastel",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Classic" => Some(ThemeName::Classic),
            "Modern" => Some(ThemeName::Modern),
            "Rainbow" => Some(ThemeName::Rainbow),
            "Neon" => Some(ThemeName::Neon),
            "Pastel" => Some(ThemeName::Pastel),
            _ => None,
        }
    }
}

impl KeyboardTheme {
    /// Classic piano theme (black and white)
    pub fn classic() -> Self {
        let white = NoteColor {
            normal: (255, 255, 255),
            pressed: (200, 200, 200),
            glow: None,
            glow_intensity: 0.0,
        };
        let black = NoteColor {
            normal: (26, 26, 26),
            pressed: (60, 60, 60),
            glow: None,
            glow_intensity: 0.0,
        };

        let is_sharp = [
            false, true, false, true, false, false, true, false, true, false, true, false,
        ];
        let notes: [NoteColor; 12] =
            is_sharp.map(|sharp| if sharp { black.clone() } else { white.clone() });

        Self {
            name: "Classic".to_string(),
            octave_theme: OctaveTheme {
                notes,
                settings: ThemeSettings {
                    border_color: (0, 0, 0),
                    corner_radius: 2.0,
                    depth_2d5: 0.0,
                    use_per_note_colors: true,
                },
            },
            variant: ThemeVariant::Classic,
        }
    }

    /// Modern theme with green highlights
    pub fn modern() -> Self {
        Self {
            name: "Modern".to_string(),
            octave_theme: OctaveTheme::default(),
            variant: ThemeVariant::Modern,
        }
    }

    pub fn classic_colors() -> Self {
        let white = NoteColor {
            normal: (255, 255, 255),
            pressed: (100, 180, 255),
            glow: None,
            glow_intensity: 0.5,
        };
        let black = NoteColor {
            normal: (26, 26, 26),
            pressed: (60, 120, 200),
            glow: None,
            glow_intensity: 0.5,
        };

        let is_sharp = [
            false, true, false, true, false, false, true, false, true, false, true, false,
        ];
        let notes: [NoteColor; 12] =
            is_sharp.map(|sharp| if sharp { black.clone() } else { white.clone() });

        Self {
            name: "Classic Colors".to_string(),
            octave_theme: OctaveTheme {
                notes,
                settings: ThemeSettings {
                    border_color: (0, 0, 0),
                    corner_radius: 2.0,
                    depth_2d5: 1.0,
                    use_per_note_colors: true,
                },
            },
            variant: ThemeVariant::Classic,
        }
    }

    /// Rainbow theme - each note has a unique color
    pub fn rainbow() -> Self {
        let notes = [
            // C - Red
            NoteColor {
                normal: (255, 200, 200),
                pressed: (255, 50, 50),
                glow: None,
                glow_intensity: 1.2,
            },
            // C# - Red-Orange
            NoteColor {
                normal: (200, 150, 150),
                pressed: (255, 100, 0),
                glow: None,
                glow_intensity: 1.2,
            },
            // D - Orange
            NoteColor {
                normal: (255, 220, 180),
                pressed: (255, 140, 0),
                glow: None,
                glow_intensity: 1.2,
            },
            // D# - Yellow-Orange
            NoteColor {
                normal: (200, 160, 130),
                pressed: (255, 180, 0),
                glow: None,
                glow_intensity: 1.2,
            },
            // E - Yellow
            NoteColor {
                normal: (255, 255, 200),
                pressed: (255, 220, 0),
                glow: None,
                glow_intensity: 1.2,
            },
            // F - Yellow-Green
            NoteColor {
                normal: (220, 255, 200),
                pressed: (180, 255, 0),
                glow: None,
                glow_intensity: 1.2,
            },
            // F# - Green
            NoteColor {
                normal: (160, 200, 150),
                pressed: (0, 200, 0),
                glow: None,
                glow_intensity: 1.2,
            },
            // G - Cyan-Green
            NoteColor {
                normal: (180, 255, 220),
                pressed: (0, 255, 128),
                glow: None,
                glow_intensity: 1.2,
            },
            // G# - Cyan
            NoteColor {
                normal: (150, 200, 200),
                pressed: (0, 200, 200),
                glow: None,
                glow_intensity: 1.2,
            },
            // A - Blue
            NoteColor {
                normal: (200, 220, 255),
                pressed: (50, 100, 255),
                glow: None,
                glow_intensity: 1.2,
            },
            // A# - Blue-Purple
            NoteColor {
                normal: (180, 160, 200),
                pressed: (100, 0, 200),
                glow: None,
                glow_intensity: 1.2,
            },
            // B - Purple
            NoteColor {
                normal: (230, 200, 255),
                pressed: (180, 0, 255),
                glow: None,
                glow_intensity: 1.2,
            },
        ];

        Self {
            name: "Rainbow".to_string(),
            octave_theme: OctaveTheme {
                notes,
                settings: ThemeSettings {
                    border_color: (50, 50, 50),
                    corner_radius: 6.0,
                    depth_2d5: 4.0,
                    use_per_note_colors: true,
                },
            },
            variant: ThemeVariant::Modern,
        }
    }

    /// Neon theme with bright glowing colors
    pub fn neon() -> Self {
        let notes = [
            NoteColor {
                normal: (30, 30, 30),
                pressed: (255, 0, 85),
                glow: Some((255, 0, 85)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (0, 255, 255),
                glow: Some((0, 255, 255)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (255, 255, 0),
                glow: Some((255, 255, 0)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (0, 255, 0),
                glow: Some((0, 255, 0)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (255, 0, 255),
                glow: Some((255, 0, 255)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (0, 128, 255),
                glow: Some((0, 128, 255)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (255, 128, 0),
                glow: Some((255, 128, 0)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (128, 0, 255),
                glow: Some((128, 0, 255)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (0, 255, 128),
                glow: Some((0, 255, 128)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (255, 0, 128),
                glow: Some((255, 0, 128)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (128, 255, 0),
                glow: Some((128, 255, 0)),
                glow_intensity: 1.5,
            },
            NoteColor {
                normal: (30, 30, 30),
                pressed: (255, 85, 0),
                glow: Some((255, 85, 0)),
                glow_intensity: 1.5,
            },
        ];

        Self {
            name: "Neon".to_string(),
            octave_theme: OctaveTheme {
                notes,
                settings: ThemeSettings {
                    border_color: (20, 20, 20),
                    corner_radius: 8.0,
                    depth_2d5: 2.0,
                    use_per_note_colors: true,
                },
            },
            variant: ThemeVariant::Modern,
        }
    }

    /// Pastel theme with soft colors
    pub fn pastel() -> Self {
        let notes = [
            NoteColor {
                normal: (255, 240, 245),
                pressed: (255, 182, 193),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (240, 248, 255),
                pressed: (173, 216, 230),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (255, 250, 240),
                pressed: (255, 228, 181),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (245, 255, 250),
                pressed: (152, 251, 152),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (255, 240, 245),
                pressed: (255, 192, 203),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (240, 255, 240),
                pressed: (144, 238, 144),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (230, 230, 250),
                pressed: (147, 112, 219),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (255, 245, 238),
                pressed: (255, 218, 185),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (240, 255, 255),
                pressed: (175, 238, 238),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (255, 250, 250),
                pressed: (255, 160, 122),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (245, 255, 245),
                pressed: (154, 205, 154),
                glow: None,
                glow_intensity: 0.8,
            },
            NoteColor {
                normal: (250, 240, 230),
                pressed: (255, 200, 150),
                glow: None,
                glow_intensity: 0.8,
            },
        ];

        Self {
            name: "Pastel".to_string(),
            octave_theme: OctaveTheme {
                notes,
                settings: ThemeSettings {
                    border_color: (200, 200, 200),
                    corner_radius: 5.0,
                    depth_2d5: 2.0,
                    use_per_note_colors: true,
                },
            },
            variant: ThemeVariant::Flat,
        }
    }

    /// Get all available predefined themes
    pub fn predefined_themes() -> Vec<Self> {
        vec![
            Self::classic(),
            Self::modern(),
            Self::rainbow(),
            Self::neon(),
            Self::pastel(),
        ]
    }

    pub fn get_theme(name: &str) -> Option<Self> {
        match name {
            "Classic" => Some(Self::classic()),
            "Modern" => Some(Self::modern()),
            "Classic Colors" => Some(Self::classic_colors()),
            "Rainbow" => Some(Self::rainbow()),
            "Neon" => Some(Self::neon()),
            "Pastel" => Some(Self::pastel()),
            "sonic_obsidian" => Some(Self::neon()),
            "classic_light" => Some(Self::classic()),
            "dark_pro" => Some(Self::modern()),
            "high_contrast" => Some(Self::rainbow()),
            _ => None,
        }
    }

    pub fn pressed_colors(&self) -> [(u8, u8, u8); 12] {
        let mut colors = [(0u8, 0u8, 0u8); 12];
        for i in 0..12 {
            colors[i] = self.octave_theme.notes[i].pressed;
        }
        colors
    }
}

/// Visual theme for the piano keyboard (legacy, kept for compatibility)
#[derive(Clone, Debug)]
pub struct PianoTheme {
    /// White key color (normal)
    pub white_key_normal: Color,
    /// White key color (pressed)
    pub white_key_pressed: Color,
    /// Black key color (normal)
    pub black_key_normal: Color,
    /// Black key color (pressed)
    pub black_key_pressed: Color,
    /// Border color
    pub border_color: Color,
    /// Glow effect intensity (0.0 - 1.0)
    pub glow_intensity: f32,
    /// Rounded corner radius
    pub corner_radius: f32,
    /// 2.5D effect depth (0.0 = flat, higher = more depth)
    pub depth_2d5: f32,
}

impl Default for PianoTheme {
    fn default() -> Self {
        Self {
            white_key_normal: Color::from_hex(0xffffff),
            white_key_pressed: Color::from_hex(0x4CAF50),
            black_key_normal: Color::from_hex(0x1a1a1a),
            black_key_pressed: Color::from_hex(0x2E7D32),
            border_color: Color::from_hex(0x000000),
            glow_intensity: 0.3,
            corner_radius: 4.0,
            depth_2d5: 3.0,
        }
    }
}

/// Preset themes
impl PianoTheme {
    /// Classic piano look (black and white)
    pub fn classic() -> Self {
        Self {
            white_key_normal: Color::from_hex(0xffffff),
            white_key_pressed: Color::from_hex(0xcccccc),
            black_key_normal: Color::from_hex(0x1a1a1a),
            black_key_pressed: Color::from_hex(0x333333),
            border_color: Color::from_hex(0x000000),
            glow_intensity: 0.0,
            corner_radius: 2.0,
            depth_2d5: 0.0,
        }
    }

    /// Modern look with green highlights
    pub fn modern() -> Self {
        Self::default()
    }

    /// 2.5D effect with depth
    pub fn depth_2d5() -> Self {
        Self {
            white_key_normal: Color::from_hex(0xf5f5f5),
            white_key_pressed: Color::from_hex(0x66BB6A),
            black_key_normal: Color::from_hex(0x212121),
            black_key_pressed: Color::from_hex(0x43A047),
            border_color: Color::from_hex(0x424242),
            glow_intensity: 0.4,
            corner_radius: 6.0,
            depth_2d5: 8.0,
        }
    }

    /// Flat design (no 3D effects)
    pub fn flat() -> Self {
        Self {
            white_key_normal: Color::from_hex(0xffffff),
            white_key_pressed: Color::from_hex(0xFF9800),
            black_key_normal: Color::from_hex(0x263238),
            black_key_pressed: Color::from_hex(0xFFB74D),
            border_color: Color::from_hex(0xECEFF1),
            glow_intensity: 0.2,
            corner_radius: 0.0,
            depth_2d5: 0.0,
        }
    }
}

/// Animation state for a key
#[derive(Clone, Debug)]
struct KeyAnimation {
    /// Animation value (0.0 = released, 1.0 = fully pressed)
    value: f32,
    /// Target value
    target: f32,
    /// Animation speed (higher = faster)
    speed: f32,
}

impl KeyAnimation {
    fn new() -> Self {
        Self {
            value: 0.0,
            target: 0.0,
            speed: 8.0, // Animation speed
        }
    }

    fn update(&mut self, dt: f32, is_actually_pressed: bool) {
        if is_actually_pressed {
            if self.target < 0.01 {
                self.target = 1.0;
            }
            if self.value < 0.01 {
                self.value = self.target;
            }
        } else {
            self.target = 0.0;
            let diff = self.target - self.value;
            self.value += diff * self.speed * dt;
        }

        self.value = self.value.clamp(0.0, 1.0);
    }

    fn press(&mut self) {
        self.target = 1.0;
        self.value = 1.0;
    }

    fn press_deferred(&mut self) {
        self.target = 1.0;
    }

    fn press_with_pressure(&mut self, pressure: f32) {
        let p = pressure.clamp(0.0, 1.0);
        self.target = p;
        self.value = p;
    }

    fn release(&mut self) {
        self.target = 0.0;
        // Don't immediately reset value - let it interpolate naturally
        // This ensures smooth transitions and prevents visual glitches
    }

    fn is_pressed(&self) -> bool {
        self.target > 0.5
    }
}

/// Where the keys are drawn when a note view places them; without one they follow the
/// window along its bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyboardFrame {
    /// Keys side by side, the piano's range across `rect`.
    Horizontal { rect: Rect },
    /// Keys standing on their side, `low` at the bottom: a row of equal height for every
    /// semitone, the black keys over the white ones.
    Upright { rect: Rect, low: u8, high: u8 },
}

/// A key filling from its bottom: what is due on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyFill {
    /// The share of the key that is filled, 0 to 1.
    pub amount: f32,
    pub alpha: f32,
    pub colour: [u8; 3],
    /// An outline round the fill, for the hollow looks.
    pub outline: bool,
}

/// One [`KeyFill`] or none for each pitch.
pub type KeyFills = [Option<KeyFill>; 128];

/// How long a black key is, as a share of the white ones.
const UPRIGHT_BLACK: f32 = 0.62;
/// Between an upright key's end and its name.
const NAME_SIDE: f32 = 8.0;
/// How far right of an upright keyboard the middle of a hit label is.
const HIT_ASIDE: f32 = 80.0;
/// Width of the outline round a hollow note's fill.
const FILL_OUTLINE: f32 = 3.0;

fn is_black(note: u8) -> bool {
    [1, 3, 6, 8, 10].contains(&(note % 12))
}

/// The top and height of the row of `note` in an upright keyboard of `low..=high`.
pub fn upright_row(rect: Rect, low: u8, high: u8, note: u8) -> (f32, f32) {
    let row = rect.h / f32::from(high.saturating_sub(low) + 1);
    (rect.y + (f32::from(high) - f32::from(note)) * row, row)
}

/// Visual state of a piano key
#[derive(Clone, Debug)]
struct VisualKey {
    note: u8,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    is_sharp: bool,
    animation: KeyAnimation,
}

/// Enhanced piano keyboard renderer
pub struct PianoKeyboardRenderer {
    layout: KeyboardLayout,
    keys: Vec<VisualKey>,
    theme: KeyboardTheme,
    position: (f32, f32),
    size: (f32, f32),
    window_width: f32,
    window_height: f32,

    mouse_pressed_keys: HashMap<u8, bool>,
    mouse_is_down: bool,
    /// Where a note view put the keys, if it did.
    frame: Option<KeyboardFrame>,

    keyboard_pressed_notes: HashMap<u8, bool>,

    pressed_keys_sources: HashMap<u8, HashSet<InputSource>>,

    pressure_sensitive: bool,

    style: NoteStyle,
    key_names: KeyNames,
    /// The hand each pitch was last played by, which colours it.
    key_hands: [Option<Hand>; 128],
}

impl PianoKeyboardRenderer {
    /// Create a new piano keyboard renderer
    pub fn new(layout: KeyboardLayout, config: &Config) -> Self {
        let window_width = vw();
        let window_height = vh();

        let (width, height) = Self::calculate_keyboard_size(window_width, window_height);
        let (x, y) = Self::calculate_keyboard_position(width, height, window_height);

        let keys = Self::build_visual_keys(&layout, x, y, width, height);

        Self::with_look(
            (x, y, width, height),
            keys,
            layout,
            config.piano_theme_name(),
            NoteStyle::from_config(config),
            config.key_names(),
        )
    }

    /// A keyboard drawn at `x, y, w, h` with the given piano theme and names, for a preview
    /// outside the play view.
    pub fn preview(
        layout: KeyboardLayout,
        (x, y, w, h): (f32, f32, f32, f32),
        theme_name: &str,
        style: NoteStyle,
        key_names: KeyNames,
    ) -> Self {
        let keys = Self::build_visual_keys(&layout, x, y, w, h);
        Self::with_look((x, y, w, h), keys, layout, theme_name, style, key_names)
    }

    fn with_look(
        (x, y, width, height): (f32, f32, f32, f32),
        keys: Vec<VisualKey>,
        layout: KeyboardLayout,
        theme_name: &str,
        style: NoteStyle,
        key_names: KeyNames,
    ) -> Self {
        let theme = KeyboardTheme::get_theme(theme_name).unwrap_or_else(|| {
            log::warn!(
                "Unknown theme name '{}', falling back to Modern",
                theme_name
            );
            KeyboardTheme::modern()
        });

        Self {
            layout,
            keys,
            theme,
            position: (x, y),
            size: (width, height),
            window_width: vw(),
            window_height: vh(),
            frame: None,
            mouse_pressed_keys: HashMap::new(),
            mouse_is_down: false,
            keyboard_pressed_notes: HashMap::new(),
            pressed_keys_sources: HashMap::new(),
            pressure_sensitive: false,
            style,
            key_names,
            key_hands: std::array::from_fn(|p| Some(hand_or_split(None, p as u8))),
        }
    }

    /// The naming and colouring of the keys.
    pub fn set_note_style(&mut self, style: NoteStyle, key_names: KeyNames) {
        self.style = style;
        self.key_names = key_names;
    }

    /// The hand of each pitch now sounding or about to. A pitch not listed keeps the hand it
    /// had (a fading key keeps its colour); at first it is split at middle C.
    pub fn set_key_hands(&mut self, hands: impl Iterator<Item = (u8, Option<Hand>)>) {
        for (note, hand) in hands {
            if let Some(slot) = self.key_hands.get_mut(usize::from(note)) {
                *slot = hand;
            }
        }
    }

    /// Set the visual theme
    pub fn set_theme(&mut self, theme: KeyboardTheme) {
        self.theme = theme;
    }

    /// Get note color for a specific MIDI note
    fn get_note_color(&self, note: u8) -> &NoteColor {
        let note_index = (note % 12) as usize;
        self.theme.octave_theme.note_color(note_index)
    }

    /// Update keyboard layout and recalculate key positions
    pub fn set_layout(&mut self, layout: KeyboardLayout) {
        self.layout = layout;
        self.rebuild();
    }

    /// Put the keys where a note view wants them, or back where they follow the window.
    pub fn set_frame(&mut self, frame: Option<KeyboardFrame>) {
        // A new window is `update_window_size`'s to follow.
        if frame == self.frame {
            return;
        }
        self.frame = frame;
        self.window_width = vw();
        self.window_height = vh();
        if frame.is_none() {
            let (width, height) = Self::calculate_keyboard_size(vw(), vh());
            self.size = (width, height);
            self.position = Self::calculate_keyboard_position(width, height, vh());
        }
        self.rebuild();
    }

    pub fn frame(&self) -> Option<KeyboardFrame> {
        self.frame
    }

    /// Build the keys for the frame, the position and the size now set.
    fn rebuild(&mut self) {
        if let Some(KeyboardFrame::Horizontal { rect } | KeyboardFrame::Upright { rect, .. }) =
            self.frame
        {
            self.position = (rect.x, rect.y);
            self.size = (rect.w, rect.h);
        }
        let ((x, y), (w, h)) = (self.position, self.size);
        self.keys = match self.frame {
            Some(KeyboardFrame::Upright { rect, low, high }) => {
                Self::build_upright_keys(rect, low, high)
            }
            _ => Self::build_visual_keys(&self.layout, x, y, w, h),
        };
        self.restore_pressed_state();
    }

    /// The keys of an upright keyboard, lowest first. A white key reaches half way into the
    /// row of a black neighbour, under it.
    fn build_upright_keys(rect: Rect, low: u8, high: u8) -> Vec<VisualKey> {
        (low..=high)
            .map(|note| {
                let (top, row) = upright_row(rect, low, high, note);
                let sharp = is_black(note);
                let (mut y, mut bottom) = (top, top + row);
                if !sharp {
                    if note < high && is_black(note + 1) {
                        y -= row / 2.0;
                    }
                    if note > low && is_black(note - 1) {
                        bottom += row / 2.0;
                    }
                }
                VisualKey {
                    note,
                    x: rect.x,
                    y,
                    width: if sharp {
                        rect.w * UPRIGHT_BLACK
                    } else {
                        rect.w
                    },
                    height: bottom - y,
                    is_sharp: sharp,
                    animation: KeyAnimation::new(),
                }
            })
            .collect()
    }

    /// Rebuild keyboard layout from config range
    pub fn rebuild_from_config(&mut self, config: &Config) {
        let range = config.piano_range();
        let keyboard_range = piano_layout::KeyboardRange::new(range.clone());
        let sizing = piano_layout::Sizing::new(40.0, 120.0);
        let layout = KeyboardLayout::from_range(sizing, keyboard_range);
        self.set_layout(layout);
    }

    fn restore_pressed_state(&mut self) {
        let pressed: Vec<u8> = self.pressed_keys_sources.keys().copied().collect();
        for note in pressed {
            if let Some(key) = self.get_render_key_mut(note) {
                key.animation.target = 1.0;
                key.animation.value = 1.0;
            }
        }
    }

    /// Update window size and recalculate positions
    pub fn update_window_size(&mut self) {
        let new_width = vw();
        let new_height = vh();

        if new_width != self.window_width || new_height != self.window_height {
            log::debug!(
                "[KB] REBUILD in update_window_size: {}x{} -> {}x{}",
                self.window_width,
                self.window_height,
                new_width,
                new_height
            );
            self.window_width = new_width;
            self.window_height = new_height;

            if self.frame.is_some() {
                self.rebuild();
                return;
            }
            let (width, height) = Self::calculate_keyboard_size(new_width, new_height);
            let (x, y) = Self::calculate_keyboard_position(width, height, new_height);

            self.size = (width, height);
            self.position = (x, y);

            self.keys = Self::build_visual_keys(&self.layout, x, y, width, height);
            self.restore_pressed_state();
        }
    }

    pub fn set_position_and_size(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let new_ww = vw();
        let new_wh = vh();
        if (self.position.0 - x).abs() < 0.1
            && (self.position.1 - y).abs() < 0.1
            && (self.size.0 - w).abs() < 0.1
            && (self.size.1 - h).abs() < 0.1
            && (self.window_width - new_ww).abs() < 0.1
            && (self.window_height - new_wh).abs() < 0.1
        {
            return;
        }
        log::debug!(
            "[KB] REBUILD in set_position_and_size: pos=({},{}) size=({},{}) window=({},{})",
            x,
            y,
            w,
            h,
            new_ww,
            new_wh
        );
        self.window_width = new_ww;
        self.window_height = new_wh;
        self.size = (w, h);
        self.position = (x, y);
        self.keys = Self::build_visual_keys(&self.layout, x, y, w, h);
        self.restore_pressed_state();
    }

    /// Calculate keyboard size based on window dimensions
    fn calculate_keyboard_size(window_width: f32, window_height: f32) -> (f32, f32) {
        let width = window_width * 0.95; // 95% of window width
        let height = window_height * 0.2; // 20% of window height
        (width, height)
    }

    /// Calculate keyboard position (bottom center)
    fn calculate_keyboard_position(width: f32, height: f32, window_height: f32) -> (f32, f32) {
        let x = (vw() - width) / 2.0;
        let y = window_height - height - 20.0; // 20px from bottom
        (x, y)
    }

    fn build_visual_keys(
        layout: &KeyboardLayout,
        offset_x: f32,
        offset_y: f32,
        total_width: f32,
        total_height: f32,
    ) -> Vec<VisualKey> {
        let scale_x = total_width / layout.width;

        let range_start = layout.range.start();

        layout
            .keys
            .iter()
            .enumerate()
            .map(|(i, key)| {
                let x = offset_x + key.x() * scale_x;
                let y = offset_y;
                let width = key.width() * scale_x;
                let height = if key.kind().is_sharp() {
                    total_height * 0.65
                } else {
                    total_height
                };
                let note_id = key.note_id();

                // Calculate the actual MIDI note number
                // The note_id is the position within the octave (0-11)
                // We need to add the octave offset to get the actual MIDI note number
                let midi_note = range_start + i as u8;

                VisualKey {
                    note: midi_note,
                    x,
                    y,
                    width,
                    height,
                    is_sharp: key.kind().is_sharp(),
                    animation: KeyAnimation::new(),
                }
            })
            .collect()
    }

    /// Handle mouse input
    pub fn handle_mouse_input(
        &mut self,
        mouse_pos: Vec2,
        mouse_button: MouseButton,
        is_pressed: bool,
    ) -> Option<Vec<u8>> {
        log::debug!(
            "[DEBUG] [handle_mouse_input] Entry\n  - Context: mouse_pos=({:.1},{:.1}), mouse_button={:?}, is_pressed={}",
            mouse_pos.x,
            mouse_pos.y,
            mouse_button,
            is_pressed
        );

        if mouse_button != MouseButton::Left {
            log::debug!("[DEBUG] [handle_mouse_input] Exit: Not left mouse button, ignoring");
            return None;
        }

        if is_pressed {
            self.mouse_is_down = true;
            if let Some(note) = self.get_key_at_position(mouse_pos) {
                log::debug!(
                    "[DEBUG] [handle_mouse_input] Action: Key pressed at position, note={}",
                    note
                );
                self.mouse_pressed_keys.insert(note, true);
                // Add to unified pressed state
                self.add_input_source(note, InputSource::Mouse);
                return Some(vec![note]);
            } else {
                log::debug!("[DEBUG] [handle_mouse_input] No key at position");
            }
        } else {
            self.mouse_is_down = false;
            let released_notes: Vec<u8> = self.mouse_pressed_keys.keys().copied().collect();
            log::debug!(
                "[DEBUG] [handle_mouse_input] Action: Releasing {} notes: {:?}",
                released_notes.len(),
                released_notes
            );
            for note in &released_notes {
                // Remove from unified pressed state
                self.remove_input_source(*note, InputSource::Mouse);
            }
            self.mouse_pressed_keys.clear();
            return Some(released_notes);
        }

        log::debug!("[DEBUG] [handle_mouse_input] Exit: No action taken");
        None
    }

    /// Handle mouse drag (return notes that started being pressed)
    /// The pointer is holding this key.
    pub fn mouse_holds(&self, note: u8) -> bool {
        self.mouse_pressed_keys.contains_key(&note)
    }

    pub fn handle_mouse_drag(&mut self, mouse_pos: Vec2) -> Option<Vec<u8>> {
        log::debug!(
            "[DEBUG] [handle_mouse_drag] Entry\n  - Context: mouse_pos=({:.1},{:.1}), mouse_is_down={}",
            mouse_pos.x,
            mouse_pos.y,
            self.mouse_is_down
        );

        if !self.mouse_is_down {
            log::debug!("[DEBUG] [handle_mouse_drag] Exit: Mouse not down, ignoring");
            return None;
        }

        let mut new_pressed_notes = Vec::new();

        if let Some(note) = self.get_key_at_position(mouse_pos) {
            if !self.mouse_pressed_keys.contains_key(&note) {
                // New key pressed during drag
                log::debug!(
                    "[DEBUG] [handle_mouse_drag] Action: New key pressed during drag, note={}",
                    note
                );
                self.mouse_pressed_keys.insert(note, true);
                // Add to unified pressed state
                self.add_input_source(note, InputSource::Mouse);
                new_pressed_notes.push(note);
            }
        }

        // Check for released keys (mouse moved off a key)
        let keys_to_release: Vec<u8> = self
            .mouse_pressed_keys
            .iter()
            .filter(|(note, _)| {
                if let Some(key) = self.get_key_key(**note) {
                    !self.is_point_in_key(mouse_pos, &key)
                } else {
                    false
                }
            })
            .map(|(note, _)| *note)
            .collect();

        if !keys_to_release.is_empty() {
            log::debug!(
                "[DEBUG] [handle_mouse_drag] Action: Releasing {} keys during drag: {:?}",
                keys_to_release.len(),
                keys_to_release
            );
        }

        for note in keys_to_release {
            self.mouse_pressed_keys.remove(&note);
            // Remove from unified pressed state
            self.remove_input_source(note, InputSource::Mouse);
        }

        if new_pressed_notes.is_empty() {
            log::debug!("[DEBUG] [handle_mouse_drag] Exit: No new keys pressed");
            None
        } else {
            log::debug!(
                "[DEBUG] [handle_mouse_drag] Exit: Returning {} new pressed notes: {:?}",
                new_pressed_notes.len(),
                new_pressed_notes
            );
            Some(new_pressed_notes)
        }
    }

    fn get_key_at_position(&self, pos: Vec2) -> Option<u8> {
        // Check black keys first (they're on top)
        for key in self.keys.iter().filter(|k| k.is_sharp) {
            if self.is_point_in_key(pos, key) {
                return Some(key.note);
            }
        }

        // Then check white keys
        for key in self.keys.iter().filter(|k| !k.is_sharp) {
            if self.is_point_in_key(pos, key) {
                return Some(key.note);
            }
        }

        None
    }

    /// Check if point is within key bounds
    fn is_point_in_key(&self, pos: Vec2, key: &VisualKey) -> bool {
        pos.x >= key.x
            && pos.x <= key.x + key.width
            && pos.y >= key.y
            && pos.y <= key.y + key.height
    }

    /// Get visual key by note number
    fn get_render_key(&self, note: u8) -> Option<&VisualKey> {
        self.keys.iter().find(|k| k.note == note)
    }

    /// Get mutable visual key by note number
    fn get_render_key_mut(&mut self, note: u8) -> Option<&mut VisualKey> {
        self.keys.iter_mut().find(|k| k.note == note)
    }

    /// Get key struct (helper for drag detection)
    fn get_key_key(&self, note: u8) -> Option<VisualKey> {
        self.get_render_key(note).cloned()
    }

    fn set_key_pressed(&mut self, note: u8, pressed: bool) {
        let use_deferred = self.pressure_sensitive;
        if let Some(key) = self.get_render_key_mut(note) {
            if pressed {
                if use_deferred {
                    key.animation.press_deferred();
                } else {
                    key.animation.press();
                }
            } else {
                key.animation.release();
            }
        }
    }

    pub fn set_key_pressure(&mut self, note: u8, pressure: f32) {
        if !self.pressure_sensitive {
            return;
        }
        if let Some(key) = self.get_render_key_mut(note) {
            key.animation.press_with_pressure(pressure);
        }
    }

    pub fn set_all_keys_pressure(&mut self, pressure: f32) {
        if !self.pressure_sensitive {
            return;
        }
        let p = pressure.clamp(0.0, 1.0);
        let notes: Vec<u8> = self.pressed_keys_sources.keys().copied().collect();
        for note in notes {
            if let Some(key) = self.get_render_key_mut(note) {
                key.animation.press_with_pressure(p);
            }
        }
    }

    pub fn set_pressure_sensitive(&mut self, enabled: bool) {
        self.pressure_sensitive = enabled;
    }

    /// Handle keyboard MIDI note events
    pub fn handle_note_event(&mut self, note: u8, velocity: u8) {
        self.note_event(note, velocity, InputSource::Midi);
    }

    /// A note the game plays (velocity 0 ends it).
    pub fn handle_song_note(&mut self, note: u8, velocity: u8) {
        self.note_event(note, velocity, InputSource::Song);
    }

    fn note_event(&mut self, note: u8, velocity: u8, source: InputSource) {
        let pressed = velocity > 0;
        let key_range_start = self.keys.first().map(|k| k.note).unwrap_or(255);
        let key_range_end = self.keys.last().map(|k| k.note).unwrap_or(0);
        let found = self.keys.iter().any(|k| k.note == note);
        log::debug!(
            "[KB-EVENT] note={} vel={} pressed={} keys={}-{} found={}",
            note,
            velocity,
            pressed,
            key_range_start,
            key_range_end,
            found
        );

        if pressed {
            self.keyboard_pressed_notes.insert(note, true);
            self.add_input_source(note, source);
        } else {
            self.keyboard_pressed_notes.remove(&note);
            self.remove_input_source(note, source);
        }

        // The other one of the player and the game may still hold it.
        let held = self.is_key_pressed(note);
        if let Some(key) = self.get_render_key_mut(note) {
            if pressed {
                key.animation.press();
            } else if !held {
                key.animation.release();
            }
        }
    }

    /// Highlight a key visually without triggering audio (for learn mode)
    pub fn highlight_key(&mut self, note: u8, highlight: bool) {
        self.set_key_pressed(note, highlight);
    }

    /// Where a key is drawn: its left edge and width.
    pub fn key_span(&self, note: u8) -> Option<(f32, f32)> {
        self.keys
            .iter()
            .find(|k| k.note == note)
            .map(|k| (k.x, k.width))
    }

    /// Add an input source for a pressed key
    fn add_input_source(&mut self, note: u8, source: InputSource) {
        self.pressed_keys_sources
            .entry(note)
            .or_insert_with(HashSet::new)
            .insert(source);
    }

    /// Remove an input source for a pressed key
    fn remove_input_source(&mut self, note: u8, source: InputSource) {
        if let Some(sources) = self.pressed_keys_sources.get_mut(&note) {
            sources.remove(&source);
            if sources.is_empty() {
                self.pressed_keys_sources.remove(&note);
            }
        }
    }

    /// Check if a key is pressed by any input source
    fn is_key_pressed(&self, note: u8) -> bool {
        self.pressed_keys_sources.contains_key(&note)
    }

    /// What a key shows: how far down it looks and the fill on it. A fill shows until the
    /// player holds the key, also while the game plays its note.
    pub(crate) fn key_look(&self, note: u8, fill: Option<KeyFill>) -> (f32, Option<KeyFill>) {
        let player = self
            .pressed_keys_sources
            .get(&note)
            .is_some_and(|s| s.iter().any(|s| *s != InputSource::Song));
        let fill = fill.filter(|f| f.amount > 0.0 && !player);
        let anim = match self.get_render_key(note) {
            Some(key) if fill.is_none() => key.animation.value,
            _ => 0.0,
        };
        (anim, fill)
    }

    /// Update animations
    pub fn update(&mut self, dt: f32) {
        self.update_window_size();

        let pressed_notes: Vec<u8> = self.pressed_keys_sources.keys().copied().collect();

        let mut diagnostics = Vec::new();
        for key in &mut self.keys {
            let is_actually_pressed = pressed_notes.contains(&key.note);
            if is_actually_pressed && key.animation.value < 0.01 {
                diagnostics.push((key.note, key.animation.value));
            }
            key.animation.update(dt, is_actually_pressed);
        }
        for (note, val) in diagnostics {
            log::debug!("[KB-UPDATE] note={} pressed but anim={:.3}!", note, val);
        }
    }

    pub fn render(&self) {
        self.render_filled(None);
    }

    /// Draw the keys, each filled as `fills` says while nothing holds it down.
    pub fn render_filled(&self, fills: Option<&KeyFills>) {
        let plan = match self.frame {
            Some(KeyboardFrame::Upright { .. }) => self.upright_name_plan(),
            _ => self.name_plan(),
        };
        let fill = |note: u8| fills.and_then(|f| f.get(usize::from(note)).copied().flatten());
        for key in self.keys.iter().filter(|k| !k.is_sharp) {
            self.render_key(key, plan, fill(key.note));
        }

        for key in self.keys.iter().filter(|k| k.is_sharp) {
            self.render_key(key, plan, fill(key.note));
        }
    }

    /// Names on an upright keyboard go by the height of the keys: the white ones, which
    /// are higher than a row, can be named where the black ones cannot.
    fn upright_name_plan(&self) -> NamePlan {
        let line = TextStyle::Caption.spec().line_height * 0.8;
        let lowest = |sharp: bool| {
            self.keys
                .iter()
                .filter(|k| k.is_sharp == sharp)
                // A white key cut short at an end of the range does not decide.
                .skip(usize::from(!sharp))
                .map(|k| k.height)
                .fold(f32::INFINITY, f32::min)
        };
        let (white_h, black_h) = (lowest(false), lowest(true));
        let white = match self.key_names {
            KeyNames::Off => WhiteNames::None,
            KeyNames::All if white_h >= line => WhiteNames::All,
            KeyNames::OnlyC if white_h >= line => WhiteNames::CWithOctave,
            _ if white_h >= line * 0.75 => WhiteNames::C,
            _ => WhiteNames::None,
        };
        NamePlan {
            white,
            black: white == WhiteNames::All && black_h >= line,
        }
    }

    /// The name on an upright key, at its free end.
    fn render_upright_name(&self, key: &VisualKey, plan: NamePlan, ink: [u8; 3]) {
        let Some(KeyboardFrame::Upright { rect, low, high }) = self.frame else {
            return;
        };
        let style = TextStyle::Caption;
        let color = Color::from_rgba(ink[0], ink[1], ink[2], 255);
        // A white key shows right of the black ones, over its whole height.
        let middle = if key.is_sharp {
            let (top, row) = upright_row(rect, low, high, key.note);
            top + row / 2.0
        } else {
            key.y + key.height / 2.0
        };
        let baseline = middle + style.spec().size * 0.36;
        let is_c = key.note.is_multiple_of(12);
        let name = self.style.name(key.note);
        let right = key.x + key.width - NAME_SIDE;
        let centred = |width: f32| right - width / 2.0;
        match (key.is_sharp, plan.white) {
            (true, _) if plan.black => {
                let cx = centred(note_name_width(&name, style));
                draw_note_name(&name, cx, baseline, style, color);
            }
            (false, WhiteNames::All) => {
                let cx = centred(note_name_width(&name, style));
                draw_note_name(&name, cx, baseline, style, color);
            }
            (false, WhiteNames::CWithOctave) if is_c => {
                let text = self.style.text_with_octave(key.note);
                draw_styled_centred(
                    &text,
                    centred(text_width(&text, style)),
                    baseline,
                    style,
                    color,
                );
            }
            (false, WhiteNames::C) if is_c => {
                let cx = centred(note_name_width(&name, style));
                draw_note_name(&name, cx, baseline, style, color);
            }
            _ => {}
        }
    }

    /// Which names fit: all white keys must hold the widest white name, else only the C keys
    /// are named (without octave if need be); black keys are all named or none is.
    fn name_plan(&self) -> NamePlan {
        let style = TextStyle::Caption;
        let narrowest = |sharp: bool| {
            self.keys
                .iter()
                .filter(|k| k.is_sharp == sharp)
                .map(|k| k.width)
                .fold(f32::INFINITY, f32::min)
                - 2.0
        };
        let (white_w, black_w) = (narrowest(false), narrowest(true));
        // One octave from middle C, split in white and black pitches.
        let widest = |sharp: bool| {
            (60u8..72)
                .filter(|p| [1, 3, 6, 8, 10].contains(&(p % 12)) == sharp)
                .map(|p| {
                    let name = self.style.name(p);
                    if sharp {
                        // Two lines: the letters, then the accidental.
                        let sign = match name.accidental {
                            Accidental::Natural => 0.0,
                            _ => style.spec().size * ACCIDENTAL_W,
                        };
                        text_width(name.letter, style).max(sign)
                    } else {
                        note_name_width(&name, style)
                    }
                })
                .fold(0.0, f32::max)
        };
        let c_with_octave = || {
            self.keys
                .iter()
                .filter(|k| k.note % 12 == 0)
                .all(|k| text_width(&self.style.text_with_octave(k.note), style) <= white_w)
        };
        let fits = widest(false) <= white_w;
        let white = match self.key_names {
            KeyNames::Off => WhiteNames::None,
            KeyNames::All if fits => WhiteNames::All,
            KeyNames::OnlyC if fits && c_with_octave() => WhiteNames::CWithOctave,
            KeyNames::All | KeyNames::OnlyC => WhiteNames::C,
        };
        NamePlan {
            white,
            black: white == WhiteNames::All && widest(true) <= black_w,
        }
    }

    /// The name on a key, in `ink`.
    fn render_key_name(&self, key: &VisualKey, plan: NamePlan, ink: [u8; 3]) {
        let style = TextStyle::Caption;
        let color = Color::from_rgba(ink[0], ink[1], ink[2], 255);
        let cx = key.x + key.width / 2.0;
        let name = self.style.name(key.note);
        if key.is_sharp {
            if !plan.black {
                return;
            }
            let bottom = key.y + key.height - BLACK_NAME_BOTTOM;
            if name.accidental == Accidental::Natural {
                draw_styled_centred(name.letter, cx, bottom, style, color);
            } else {
                draw_styled_centred(name.letter, cx, bottom - BLACK_NAME_LINE, style, color);
                let size = style.spec().size;
                let x = cx - size * ACCIDENTAL_W / 2.0;
                draw_accidental(name.accidental, x, bottom, size, color);
            }
            return;
        }
        let baseline = key.y + key.height - NAME_BOTTOM;
        let is_c = key.note.is_multiple_of(12);
        match plan.white {
            WhiteNames::All => draw_note_name(&name, cx, baseline, style, color),
            WhiteNames::CWithOctave if is_c => {
                let text = self.style.text_with_octave(key.note);
                draw_styled_centred(&text, cx, baseline, style, color);
            }
            WhiteNames::C if is_c => draw_note_name(&name, cx, baseline, style, color),
            _ => {}
        }
    }

    /// Render a single key
    fn render_key(&self, key: &VisualKey, names: NamePlan, fill: Option<KeyFill>) {
        let note_color = self.get_note_color(key.note);
        let settings = &self.theme.octave_theme.settings;

        // Use per-note colors if enabled, otherwise fall back to simple white/black
        let (base_rgb, pressed_rgb) = if settings.use_per_note_colors {
            (note_color.normal, note_color.pressed)
        } else {
            // Fallback to simple white/black based on key type
            if key.is_sharp {
                ((26, 26, 26), (46, 125, 50))
            } else {
                ((255, 255, 255), (76, 175, 80))
            }
        };

        // With the piano theme's colours the keys look as the theme says; otherwise a pressed
        // key takes the colour of its note.
        let look = (self.style.colours != NoteColours::PianoTheme).then(|| {
            let hand = self.key_hands.get(usize::from(key.note)).copied().flatten();
            self.style.look(key.note, hand)
        });
        let pressed_rgb = look.map_or(pressed_rgb, |l| (l.fill[0], l.fill[1], l.fill[2]));

        let base_color = Color::from_rgba(base_rgb.0, base_rgb.1, base_rgb.2, 255);
        let pressed_color = Color::from_rgba(pressed_rgb.0, pressed_rgb.1, pressed_rgb.2, 255);

        let (anim, fill) = self.key_look(key.note, fill);

        // Enhanced color interpolation for more prominent pressed state
        // When pressed (anim > 0.5), use more aggressive interpolation
        let effective_anim = if anim > 0.5 {
            // For pressed keys, use a more aggressive curve
            // This makes the pressed state more visually distinct
            anim * anim // Square the value for more aggressive transition
        } else {
            anim
        };

        let r = base_color.r + (pressed_color.r - base_color.r) * effective_anim;
        let g = base_color.g + (pressed_color.g - base_color.g) * effective_anim;
        let b = base_color.b + (pressed_color.b - base_color.b) * effective_anim;
        let color = Color { r, g, b, a: 1.0 };

        // 2.5D depth effect - enhanced for pressed keys
        if settings.depth_2d5 > 0.0 {
            let depth = settings.depth_2d5;
            // For pressed keys, reduce the depth effect to simulate being pressed down
            let effective_depth = if anim > 0.5 { depth * 0.3 } else { depth };

            let shadow_color = Color {
                r: base_color.r * 0.5,
                g: base_color.g * 0.5,
                b: base_color.b * 0.5,
                a: 1.0,
            };

            // Draw shadow/depth
            draw_rectangle(
                key.x + effective_depth,
                key.y + effective_depth,
                key.width,
                key.height,
                shadow_color,
            );
        }

        // Draw main key
        draw_rectangle(key.x, key.y, key.width, key.height, color);

        // What is due, filling the key from its bottom. A key the player holds looks pressed.
        if let Some(f) = fill {
            let h = key.height * f.amount.min(1.0);
            let y = key.y + key.height - h;
            let [r, g, b] = f.colour;
            let solid = Color::from_rgba(r, g, b, 255);
            draw_rectangle(
                key.x,
                y,
                key.width,
                h,
                Color {
                    a: f.alpha,
                    ..solid
                },
            );
            if f.outline {
                draw_rectangle_lines(key.x, y, key.width, h, FILL_OUTLINE, solid);
            }
        }

        // Draw border - enhanced for pressed keys
        let border_rgb = settings.border_color;
        let border_color = Color::from_rgba(border_rgb.0, border_rgb.1, border_rgb.2, 255);
        let border_width = if anim > 0.5 { 2.0 } else { 1.0 };

        draw_rectangle_lines(
            key.x,
            key.y,
            key.width,
            key.height,
            border_width,
            border_color,
        );

        // Glow effect
        if anim > 0.1 {
            let glow_rgb = look.map_or_else(|| note_color.glow_color(), |_| pressed_rgb);
            let glow_intensity = note_color.glow_intensity * anim;

            let glow_color = Color {
                r: glow_rgb.0 as f32 / 255.0,
                g: glow_rgb.1 as f32 / 255.0,
                b: glow_rgb.2 as f32 / 255.0,
                a: glow_intensity * 0.3,
            };

            draw_rectangle(key.x, key.y, key.width, key.height, glow_color);
        }

        // Inner highlight for pressed keys
        if anim > 0.5 {
            let highlight_color = Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.15 * anim,
            };

            let highlight_height = key.height * 0.1;
            draw_rectangle(
                key.x + 2.0,
                key.y + 2.0,
                key.width - 4.0,
                highlight_height,
                highlight_color,
            );
        }

        if self.key_names != KeyNames::Off {
            let mut resting = [base_rgb.0, base_rgb.1, base_rgb.2];
            // A name standing on a fill is inked for the colour it stands on.
            if let Some(f) = fill.filter(|f| key.height * f.amount > NAME_BOTTOM) {
                resting = std::array::from_fn(|i| {
                    let (under, over) = (f32::from(resting[i]), f32::from(f.colour[i]));
                    (under + (over - under) * f.alpha).round() as u8
                });
            }
            let ink = if anim > 0.5 {
                look.map_or_else(
                    || ink_on([pressed_rgb.0, pressed_rgb.1, pressed_rgb.2]),
                    |l| l.ink,
                )
            } else {
                let dark = if takes_dark_ink(resting) {
                    DARK.border
                } else {
                    DARK.text
                };
                [dark.r, dark.g, dark.b]
            };
            match self.frame {
                Some(KeyboardFrame::Upright { .. }) => self.render_upright_name(key, names, ink),
                _ => self.render_key_name(key, names, ink),
            }
        }
    }

    /// Outline the LUMI's 24 keys with a thin bracket; shows the pre-shift banner
    /// (`shift`: +1/-1) and, in manual mode, an arrow at the range edge (`hint`)
    /// pointing towards the next out-of-range note.
    pub fn render_lumi_range(&self, range: Option<(u8, u8)>, shift: Option<i8>, hint: Option<i8>) {
        let Some((lo, hi)) = range else { return };
        let inside: Vec<&VisualKey> = self
            .keys
            .iter()
            .filter(|k| (lo..=hi).contains(&k.note))
            .collect();
        let accent = crate::ui::theme::c(crate::ui::theme::theme().info);
        if let Some(KeyboardFrame::Upright { rect, low, high }) = self.frame {
            let span = (rect, low, high);
            match (inside.first(), inside.last()) {
                (Some(first), Some(last)) => {
                    let keys = (first.note, last.note);
                    Self::render_upright_range(span, keys, true, shift, hint, accent);
                }
                // The LUMI is wholly off the song's keys: its banner and an arrow towards it
                // stand at the nearest end.
                _ => {
                    let (end, towards) = if lo > high { (high, 1) } else { (low, -1) };
                    let hint = Some(hint.unwrap_or(towards));
                    Self::render_upright_range(span, (end, end), false, shift, hint, accent);
                }
            }
            return;
        }
        let (Some(first), Some(last)) = (inside.first(), inside.last()) else {
            return;
        };
        let x0 = first.x - 2.0;
        let x1 = last.x + last.width + 2.0;
        let y0 = first.y - 6.0;
        let y1 = first.y + first.height + 2.0;
        let t = 2.0;
        // top bar and the two end brackets
        draw_rectangle(x0, y0, x1 - x0, t, accent);
        draw_rectangle(x0, y0, t, y1 - y0, accent);
        draw_rectangle(x1 - t, y0, t, y1 - y0, accent);

        if let Some(dir) = shift {
            use crate::ui::kit::display::{CHIP_H, ChipTone, chip, chip_width};
            let text = if dir > 0 {
                "LUMI octave up"
            } else {
                "LUMI octave down"
            };
            let x = (x0 + x1) / 2.0 - chip_width(text, false) / 2.0;
            chip((x, y0 - CHIP_H - 6.0), text, ChipTone::Info, false);
        }
        if let Some(dir) = hint {
            let my = (y0 + y1) / 2.0;
            let (bx, d) = if dir > 0 {
                (x1 + 4.0, 1.0)
            } else {
                (x0 - 4.0, -1.0)
            };
            draw_triangle(
                Vec2::new(bx, my - 10.0),
                Vec2::new(bx, my + 10.0),
                Vec2::new(bx + 16.0 * d, my),
                accent,
            );
        }
    }

    /// The same overlay along an upright keyboard: the bracket stands left of the rows of
    /// `lo..=hi`, the banner is right of the keys and the arrow points up or down.
    fn render_upright_range(
        (rect, low, high): (Rect, u8, u8),
        (lo, hi): (u8, u8),
        bracket: bool,
        shift: Option<i8>,
        hint: Option<i8>,
        accent: Color,
    ) {
        let y0 = upright_row(rect, low, high, hi).0 - 2.0;
        let (top, row) = upright_row(rect, low, high, lo);
        let y1 = top + row + 2.0;
        let (x0, x1) = (rect.x - 6.0, rect.right() + 2.0);
        let t = 2.0;
        if bracket {
            draw_rectangle(x0, y0, t, y1 - y0, accent);
            draw_rectangle(x0, y0, x1 - x0, t, accent);
            draw_rectangle(x0, y1 - t, x1 - x0, t, accent);
        }

        if let Some(dir) = shift {
            use crate::ui::kit::display::{CHIP_H, ChipTone, chip};
            let text = if dir > 0 {
                "LUMI octave up"
            } else {
                "LUMI octave down"
            };
            let y = (y0 + y1) / 2.0 - CHIP_H / 2.0;
            chip((x1 + 8.0, y), text, ChipTone::Info, false);
        }
        if let Some(dir) = hint {
            let mx = (x0 + x1) / 2.0;
            let (by, d) = if dir > 0 {
                (y0 - 4.0, -1.0)
            } else {
                (y1 + 4.0, 1.0)
            };
            draw_triangle(
                Vec2::new(mx - 10.0, by),
                Vec2::new(mx + 10.0, by),
                Vec2::new(mx, by + 16.0 * d),
                accent,
            );
        }
    }

    /// Get keyboard layout (for compatibility)
    pub fn layout(&self) -> &KeyboardLayout {
        &self.layout
    }

    /// Where a hit label for `note` goes, in virtual coordinates: the key's centre x and the
    /// keyboard's top y; on an upright keyboard, so that the label stands right of the key.
    /// `None` for a note outside the keyboard's range.
    pub fn key_anchor(&self, note: u8) -> Option<(f32, f32)> {
        let key = self.keys.iter().find(|k| k.note == note)?;
        if let Some(KeyboardFrame::Upright { rect, low, high }) = self.frame {
            let (top, row) = upright_row(rect, low, high, note);
            // The label is centred on x, and drawn above y by its gap and half its line.
            let below = LABEL_GAP + TextStyle::H2.spec().line_height / 2.0;
            return Some((rect.right() + HIT_ASIDE, top + row / 2.0 + below));
        }
        Some((key.x + key.width / 2.0, self.position.1))
    }

    /// Where the keys are drawn, lowest first.
    pub fn key_spans(&self) -> Vec<KeySpan> {
        self.keys
            .iter()
            .map(|k| KeySpan {
                note: k.note,
                x: k.x,
                w: k.width,
                sharp: k.is_sharp,
            })
            .collect()
    }

    /// The area the keyboard is drawn in.
    pub fn rect(&self) -> Rect {
        let ((x, y), (w, h)) = (self.position, self.size);
        Rect::new(x, y, w, h)
    }

    /// Get current position
    pub fn position(&self) -> (f32, f32) {
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neothesia_core::config::NoteNaming;

    fn keyboard(naming: NoteNaming, names: KeyNames, width: f32) -> PianoKeyboardRenderer {
        let mut config = Config::for_tests();
        config.set_note_naming(naming);
        config.set_key_names(names);
        let range = piano_layout::KeyboardRange::new(config.piano_range());
        let layout = KeyboardLayout::from_range(piano_layout::Sizing::new(40.0, 120.0), range);
        let mut keyboard = PianoKeyboardRenderer::new(layout, &config);
        keyboard.set_position_and_size(0.0, 0.0, width, 216.0);
        keyboard
    }

    const UPRIGHT: Rect = Rect::new(112.0, 290.0, 200.0, 770.0);

    fn upright(low: u8, high: u8) -> PianoKeyboardRenderer {
        let mut k = keyboard(NoteNaming::English, KeyNames::Off, 1824.0);
        k.set_frame(Some(KeyboardFrame::Upright {
            rect: UPRIGHT,
            low,
            high,
        }));
        k
    }

    #[test]
    fn every_semitone_of_an_upright_keyboard_has_an_equal_row() {
        let k = upright(48, 72);
        assert_eq!(k.keys.len(), 25);
        let row = 770.0 / 25.0;
        for (i, key) in k.keys.iter().enumerate() {
            assert_eq!(key.note, 48 + i as u8);
            let (top, h) = upright_row(UPRIGHT, 48, 72, key.note);
            assert_eq!(h, row);
            assert!((top - (290.0 + (72 - key.note) as f32 * row)).abs() < 1e-3);
            assert_eq!(key.x, 112.0);
            if key.is_sharp {
                assert!((key.y - top).abs() < 1e-3 && (key.height - row).abs() < 1e-3);
                assert!((key.width - 124.0).abs() < 1e-3);
            } else {
                assert!(key.y <= top && key.y + key.height >= top + row);
                assert_eq!(key.width, 200.0);
            }
        }
        // The white keys cover the whole height without a gap.
        let mut whites: Vec<&VisualKey> = k.keys.iter().filter(|k| !k.is_sharp).collect();
        whites.reverse();
        assert!((whites[0].y - 290.0).abs() < 1e-3);
        for pair in whites.windows(2) {
            assert!((pair[0].y + pair[0].height - pair[1].y).abs() < 1e-3);
        }
        let last = whites[whites.len() - 1];
        assert!((last.y + last.height - 1060.0).abs() < 1e-2);
    }

    #[test]
    fn a_press_on_an_upright_key_finds_what_is_drawn_there() {
        let k = upright(48, 72);
        for note in 48..=72u8 {
            let (top, row) = upright_row(UPRIGHT, 48, 72, note);
            let y = top + row / 2.0;
            // On the key's own row: at its near end the key itself, past the black keys
            // the white key under it.
            assert_eq!(k.get_key_at_position(Vec2::new(150.0, y)), Some(note));
            let far = k.get_key_at_position(Vec2::new(300.0, y)).unwrap();
            assert!(!is_black(far));
            assert!(far.abs_diff(note) <= 1);
            if !is_black(note) {
                assert_eq!(far, note);
            }
        }
        assert_eq!(k.get_key_at_position(Vec2::new(400.0, 600.0)), None);
    }

    #[test]
    fn anchors_stand_right_of_their_upright_key() {
        let k = upright(48, 72);
        let line = TextStyle::H2.spec().line_height;
        for note in [48, 61, 72] {
            let (x, y) = k.key_anchor(note).unwrap();
            let (top, row) = upright_row(UPRIGHT, 48, 72, note);
            assert!(x > UPRIGHT.right());
            assert!((y - LABEL_GAP - line / 2.0 - (top + row / 2.0)).abs() < 1e-3);
        }
        assert_eq!(k.key_anchor(47), None);
        assert_eq!(k.key_anchor(73), None);
    }

    #[test]
    fn a_lumi_range_off_the_upright_keys_is_still_announced_at_that_end() {
        use crate::ui::kit::testing::drawn_at_scale;
        let k = upright(48, 72);
        let chip = |range| {
            let drawn = drawn_at_scale(100, || {
                k.render_lumi_range(Some(range), Some(1), None);
            });
            drawn
                .iter()
                .find(|d| d.text == "LUMI octave up")
                .map(|d| d.y + d.h / 2.0)
                .expect("the banner")
        };
        let row = UPRIGHT.h / 25.0;
        assert!((chip((84, 107)) - (UPRIGHT.y + row / 2.0)).abs() < 2.0);
        assert!((chip((21, 44)) - (UPRIGHT.bottom() - row / 2.0)).abs() < 2.0);
    }

    #[test]
    fn leaving_a_frame_gives_the_same_keys_as_before() {
        let fresh = keyboard(NoteNaming::English, KeyNames::Off, 1824.0);
        let mut k = PianoKeyboardRenderer::new(fresh.layout.clone(), &Config::for_tests());
        let spans = k.key_spans();
        let rect = k.rect();
        k.handle_note_event(60, 90);
        k.set_frame(Some(KeyboardFrame::Upright {
            rect: UPRIGHT,
            low: 70,
            high: 94,
        }));
        // A held key outside the frame's range is left out, and is still held.
        assert!(k.key_anchor(60).is_none());
        k.handle_note_event(20, 90);
        k.handle_note_event(127, 90);
        k.set_frame(Some(KeyboardFrame::Horizontal { rect: UPRIGHT }));
        assert_eq!(k.rect(), UPRIGHT);
        k.set_frame(None);
        assert_eq!(k.key_spans(), spans);
        assert_eq!(k.rect(), rect);
        assert!(k.get_render_key(60).unwrap().animation.is_pressed());
    }

    #[test]
    fn the_names_that_fit_are_drawn() {
        let plan = |names, width| keyboard(NoteNaming::Solfege, names, width).name_plan();
        assert_eq!(plan(KeyNames::Off, 1824.0).white, WhiteNames::None);
        assert_eq!(plan(KeyNames::All, 1824.0).white, WhiteNames::All);
        assert_eq!(plan(KeyNames::OnlyC, 1824.0).white, WhiteNames::CWithOctave);
        // Keys too narrow for "Sol": only the C keys, without octave.
        for names in [KeyNames::All, KeyNames::OnlyC] {
            let narrow = plan(names, 900.0);
            assert_eq!((narrow.white, narrow.black), (WhiteNames::C, false));
        }
        assert!(!plan(KeyNames::All, 1368.0).black);
        let wide = plan(KeyNames::All, 3000.0);
        assert!(wide.black);
    }

    #[test]
    fn a_key_keeps_the_hand_it_was_last_given() {
        let mut keyboard = keyboard(NoteNaming::English, KeyNames::Off, 1824.0);
        assert_eq!(keyboard.key_hands[59], Some(Hand::Left));
        assert_eq!(keyboard.key_hands[60], Some(Hand::Right));
        keyboard.set_key_hands([(60, Some(Hand::Left)), (40, None)].into_iter());
        keyboard.set_key_hands([(62, Some(Hand::Left))].into_iter());
        assert_eq!(keyboard.key_hands[60], Some(Hand::Left));
        assert_eq!(keyboard.key_hands[40], None);
    }

    #[test]
    fn the_lumi_overlay_uses_theme_tokens_only() {
        let src = include_str!("piano_keyboard.rs");
        let start = src.find("pub fn render_lumi_range").unwrap();
        let end = start + src[start..].find("/// Get keyboard layout").unwrap();
        let body = &src[start..end];
        assert!(
            !body.contains("Color::new("),
            "no colour literal in the LUMI overlay"
        );
    }
}
