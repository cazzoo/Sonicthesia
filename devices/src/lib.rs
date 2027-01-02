mod backend;
mod manager;
pub mod mic;
mod types;

#[cfg(any(test, feature = "fake"))]
pub mod fake;

pub use backend::{
    LiveTap, MidirBackend, OutputHandle, PortBackend, PortHandle, PortMessage, PortSink,
    pick_output,
};
pub use manager::{DeviceManager, MIC_ID, parse_channel_message};
pub use types::*;
