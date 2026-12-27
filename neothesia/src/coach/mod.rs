#![allow(dead_code, unused_imports)] // wired into the score screen in a later task

//! Weakness coaching: run recording, bar map, technique tags and analysis.

pub mod advice;
pub mod analysis;
pub mod bars;
pub mod recorder;
pub mod tags;

pub use recorder::{
    NoteOutcome, NoteRecord, OKAY_WINDOW_MS, RunRecord, RunRecorder, hand_for, two_part_map,
};
