//! Files the player hands over: what a dialog or a drop answers with.
//!
//! A browser cannot block while the player chooses, so every request gives back a
//! [`Picking`] to look at from the game loop. The desktop dialog blocks, and its answer is
//! ready at once.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

/// Why a file could not be taken in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Bigger than the limit of its kind.
    TooLarge,
    /// There is no room left for it.
    NoSpace,
    /// Not a kind that was asked for, or it could not be read.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub name: String,
    pub reason: Refusal,
}

/// What the player chose. Both lists are empty when they chose nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    pub files: Vec<PathBuf>,
    pub refused: Vec<Refused>,
}

/// The largest size in bytes for each file extension (lower case) that is wanted.
pub type Limits = &'static [(&'static str, u64)];

/// A choice under way.
#[derive(Debug, Clone, Default)]
pub struct Picking(Arc<Mutex<Option<Picked>>>);

impl Picking {
    pub fn answered(picked: Picked) -> Self {
        let picking = Self::default();
        picking.answer(picked);
        picking
    }

    pub fn answer(&self, picked: Picked) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(picked);
    }

    /// The answer, once it is there. Gives it only once.
    pub fn poll(&self) -> Option<Picked> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}
