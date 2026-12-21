//! Legacy sidebar: only Settings still reads its width and hit test. It goes with the Settings
//! redesign.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarSection {
    MidiLibrary,
}

pub struct Sidebar {
    pub active_section: SidebarSection,
    pub width: f32,
    pub top_offset: f32,
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            active_section: SidebarSection::MidiLibrary,
            width: 256.0,
            top_offset: 64.0,
        }
    }

    pub fn set_active_section(&mut self, section: SidebarSection) {
        self.active_section = section;
    }

    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        x <= self.width && y >= self.top_offset
    }
}
