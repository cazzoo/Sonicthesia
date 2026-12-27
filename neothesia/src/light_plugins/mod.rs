//! Players' light plug-ins in the game: the folder they are kept in, and the driver that lights
//! keyboards with them. The LUMI has its own driver in `lumi_driver`.

mod driver;
pub mod store;

pub use driver::{LightPluginDriver, LightView};
