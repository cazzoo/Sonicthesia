//! When to sync the personal space: at launch, after a finished song or lesson, every five
//! minutes on a shell page and on demand. Never during play, never two at once.

use platform::time::{Duration, Instant};

pub const INTERVAL: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Launch,
    /// A song or a lesson rung was just finished.
    Finished,
    /// "Sync now".
    Manual,
}

#[derive(Debug, Clone, Copy)]
pub struct Inputs {
    pub now: Instant,
    /// There is a server and a key on this computer.
    pub signed_in: bool,
    pub sync_on: bool,
    pub in_play: bool,
    /// The page on screen is inside the app shell (the periodic sync runs only there).
    pub shell_page: bool,
}

#[derive(Debug, Default)]
pub struct Scheduler {
    pending: bool,
    running: bool,
    last_run: Option<Instant>,
}

impl Scheduler {
    pub fn trigger(&mut self, _trigger: Trigger) {
        // Triggers while a sync waits or runs make one more run, never a queue.
        self.pending = true;
    }

    /// Whether to start a sync now; if so it counts as running until [`finished`](Self::finished).
    pub fn poll(&mut self, i: Inputs) -> bool {
        if self.running || !i.signed_in || !i.sync_on || i.in_play {
            return false;
        }
        let periodic = i.shell_page
            && self
                .last_run
                .is_some_and(|t| i.now.saturating_duration_since(t) >= INTERVAL);
        if !self.pending && !periodic {
            return false;
        }
        self.pending = false;
        self.running = true;
        self.last_run = Some(i.now);
        true
    }

    pub fn finished(&mut self) {
        self.running = false;
    }

    pub fn running(&self) -> bool {
        self.running
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(now: Instant) -> Inputs {
        Inputs {
            now,
            signed_in: true,
            sync_on: true,
            in_play: false,
            shell_page: true,
        }
    }

    #[test]
    fn waits_for_sign_in_consent_and_the_end_of_play() {
        let t = Instant::now();
        let mut s = Scheduler::default();
        assert!(!s.poll(inputs(t)), "nothing was asked for");
        s.trigger(Trigger::Launch);
        for blocked in [
            Inputs {
                signed_in: false,
                ..inputs(t)
            },
            Inputs {
                sync_on: false,
                ..inputs(t)
            },
            Inputs {
                in_play: true,
                ..inputs(t)
            },
        ] {
            assert!(!s.poll(blocked));
        }
        assert!(s.poll(inputs(t)), "the launch sync was kept");
    }

    #[test]
    fn only_one_more_is_kept_while_one_runs() {
        let t = Instant::now();
        let mut s = Scheduler::default();
        s.trigger(Trigger::Manual);
        assert!(s.poll(inputs(t)));
        s.trigger(Trigger::Finished);
        s.trigger(Trigger::Finished);
        assert!(!s.poll(inputs(t)), "one at a time");
        s.finished();
        assert!(s.poll(inputs(t)));
        s.finished();
        assert!(!s.poll(inputs(t)));
    }

    #[test]
    fn every_five_minutes_on_a_shell_page_only() {
        let t = Instant::now();
        let mut s = Scheduler::default();
        s.trigger(Trigger::Launch);
        assert!(s.poll(inputs(t)));
        s.finished();
        assert!(!s.poll(inputs(t + INTERVAL - Duration::from_secs(1))));
        let later = t + INTERVAL;
        assert!(!s.poll(Inputs {
            shell_page: false,
            ..inputs(later)
        }));
        assert!(!s.poll(Inputs {
            in_play: true,
            ..inputs(later)
        }));
        assert!(s.poll(inputs(later)));
    }
}
