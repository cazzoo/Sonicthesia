//! Light plug-ins: how a player's light-up keyboard is lit, as blocks or a small script.
//! No dependency on the app, so the game and the community server share it.

pub mod codegen;
pub mod colour;
pub mod model;

pub use codegen::*;
pub use colour::*;
pub use model::*;
