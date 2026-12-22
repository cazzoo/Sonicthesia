pub mod interaction;
// The legacy pages are ported into scene/settings one section at a time and deleted as each
// section lands; until then they are not drawn.
#[allow(dead_code)]
pub mod page;
#[allow(dead_code)]
pub mod pages;

pub use interaction::SettingsInteraction;
#[allow(unused_imports)]
pub use page::SettingsPage;
