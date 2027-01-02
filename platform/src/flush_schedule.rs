//! When the browser build saves the files: a short while after the last change, without
//! letting a stream of changes put it off for ever. Plain arithmetic, so that it is tested
//! natively. Times are milliseconds from any fixed start.

/// Save once nothing has changed for this long...
pub const DEBOUNCE_MS: f64 = 200.0;
/// ...or when the oldest unsaved change is this old.
pub const MAX_DELAY_MS: f64 = 2_000.0;
/// The wait after a failed save, doubled after each further one up to the most.
pub const RETRY_MS: f64 = 2_000.0;
pub const MAX_RETRY_MS: f64 = 60_000.0;

#[derive(Debug, Default)]
pub struct Schedule {
    /// The tree's generation as of the last save.
    saved: u64,
    /// The latest generation seen, and when it was first seen.
    seen: u64,
    seen_at: f64,
    dirty_since: Option<f64>,
    retry_at: f64,
    retry_ms: f64,
}

impl Schedule {
    /// Nothing at `generation` needs saving.
    pub fn new(generation: u64) -> Self {
        Self {
            saved: generation,
            seen: generation,
            ..Self::default()
        }
    }

    /// Whether to save now. `busy`: a save is still under way.
    pub fn due(&mut self, now: f64, generation: u64, busy: bool) -> bool {
        if generation == self.saved {
            self.dirty_since = None;
            return false;
        }
        if generation != self.seen {
            self.seen = generation;
            self.seen_at = now;
        }
        let since = *self.dirty_since.get_or_insert(now);
        !busy
            && now >= self.retry_at
            && (now - self.seen_at >= DEBOUNCE_MS || now - since >= MAX_DELAY_MS)
    }

    /// Everything up to `generation` has been taken to be saved.
    pub fn taken(&mut self, generation: u64) {
        self.saved = generation;
        self.seen = generation;
        self.dirty_since = None;
    }

    pub fn succeeded(&mut self) {
        self.retry_ms = 0.0;
        self.retry_at = 0.0;
    }

    pub fn failed(&mut self, now: f64) {
        self.retry_ms = (self.retry_ms * 2.0).clamp(RETRY_MS, MAX_RETRY_MS);
        self.retry_at = now + self.retry_ms;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_to_save_without_a_change() {
        let mut s = Schedule::new(3);
        assert!(!s.due(10_000.0, 3, false));
    }

    #[test]
    fn a_save_waits_for_the_changes_to_stop() {
        let mut s = Schedule::new(0);
        assert!(!s.due(0.0, 1, false));
        assert!(!s.due(150.0, 2, false));
        assert!(!s.due(300.0, 2, false));
        assert!(s.due(350.0, 2, false));
        s.taken(2);
        assert!(!s.due(1_000.0, 2, false));
    }

    #[test]
    fn changes_that_never_stop_are_still_saved() {
        let mut s = Schedule::new(0);
        let due_at = (0..100)
            .map(|i| (i as f64 * 100.0, i + 1))
            .find(|&(now, generation)| s.due(now, generation, false));
        assert_eq!(due_at.map(|(now, _)| now), Some(MAX_DELAY_MS));
    }

    #[test]
    fn one_save_at_a_time() {
        let mut s = Schedule::new(0);
        s.due(0.0, 1, false);
        assert!(!s.due(1_000.0, 1, true));
        assert!(s.due(1_000.0, 1, false));
    }

    #[test]
    fn a_failed_save_is_tried_again_later_and_later() {
        let mut s = Schedule::new(0);
        s.failed(0.0);
        assert!(!s.due(0.0, 1, false));
        assert!(!s.due(RETRY_MS - 1.0, 1, false));
        assert!(s.due(RETRY_MS, 1, false));
        s.failed(RETRY_MS);
        assert!(!s.due(RETRY_MS * 2.5, 1, false));
        assert!(s.due(RETRY_MS * 3.0, 1, false));
        s.succeeded();
        s.taken(1);
        s.due(20_000.0, 2, false);
        assert!(s.due(20_000.0 + DEBOUNCE_MS, 2, false));
    }
}
