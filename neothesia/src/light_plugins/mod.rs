//! Players' light plug-ins in the game: the folder they are kept in, and the driver that lights
//! keyboards with them. The LUMI has its own driver in `lumi_driver`.

mod driver;
// The editor and settings pages, which use the rest of the store, come next.
#[allow(dead_code)]
pub mod store;

pub use driver::{LightPluginDriver, LightView};
