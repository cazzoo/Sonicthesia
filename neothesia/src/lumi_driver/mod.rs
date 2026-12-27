//! LUMI key lights and automatic octave shifting: pure logic plus the app-side driver.

mod driver;
mod lights;
mod octave;
pub mod panic_hook;

pub use driver::{
    DriverSettings, LumiDriver, SongView, clamp_speed, excuse_out_of_range, notes_to_real_time,
};
// `note_lights` is the step that knows no keyboard, for lights other than the LUMI's.
#[allow(unused_imports)]
pub use lights::note_lights;
pub use lights::{LightInputs, OctaveModel, UpcomingNote, key_for_note, light_frame};
pub use octave::OctavePlanner;
