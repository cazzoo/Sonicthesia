//! In-memory rate windows, replay cache and the daily IP salt. Nothing here is persisted.

use rand::RngCore;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};

pub const DAY: i64 = 86_400;
/// Failed link claims allowed per hour, for one address and overall.
pub const CLAIM_FAILURES_PER_IP: u32 = 10;
pub const CLAIM_FAILURES_TOTAL: u32 = 100;
/// Expired entries are looked for at most this often: a pass reads the whole table.
const PRUNE_EVERY: i64 = 5;
/// A window table is pruned only once it has grown past this.
const PRUNE_ABOVE: usize = 10_000;
/// Callers a window table follows at most; a new one beyond that is refused.
const MAX_TRACKED: usize = 100_000;

/// Requests of each caller within the last minute.
#[derive(Default)]
struct Window {
    seen: HashMap<String, VecDeque<i64>>,
    pruned_at: i64,
}

impl Window {
    /// Count a request; false when `who` is over `max` in the last 60 s.
    fn allow(&mut self, who: &str, now: i64, max: u32) -> bool {
        if self.seen.len() > PRUNE_ABOVE && (now - self.pruned_at).abs() >= PRUNE_EVERY {
            self.pruned_at = now;
            self.seen
                .retain(|_, q| q.back().is_some_and(|t| *t > now - 60));
        }
        if self.seen.len() >= MAX_TRACKED && !self.seen.contains_key(who) {
            return false;
        }
        let q = self.seen.entry(who.to_string()).or_default();
        while q.front().is_some_and(|t| *t <= now - 60) {
            q.pop_front();
        }
        if q.len() as u32 >= max {
            return false;
        }
        q.push_back(now);
        true
    }
}

/// What is counted per day, and only when it succeeds.
#[derive(Debug, Clone, Copy)]
pub enum Daily {
    /// Accounts created, per ip hash.
    Account,
    /// Items uploaded, per key.
    Upload,
}

#[derive(Default)]
pub struct Limiter {
    salt_day: i64,
    salt: [u8; 32],
    /// Signed requests per key.
    per_key: Window,
    /// Requests per ip hash.
    per_ip: Window,
    /// Accounts created per (day, ip hash).
    accounts: HashMap<(i64, String), u32>,
    /// Reports per (day, key).
    reports: HashMap<(i64, String), u32>,
    /// Uploads per (day, key).
    uploads: HashMap<(i64, String), u32>,
    /// Score submissions per (hour, key).
    scores: HashMap<(i64, String), u32>,
    /// Failed link claims per (hour, ip hash); the empty hash holds the total.
    claim_failures: HashMap<(i64, String), u32>,
    /// Songs added to a personal space per (day, account).
    space_changes: HashMap<(i64, String), u32>,
}

impl Limiter {
    /// `sha256(daily_salt || ip)` as hex. The salt is random per UTC day and kept in memory only.
    pub fn ip_hash(&mut self, ip: &str, now: i64) -> String {
        let day = now.div_euclid(DAY);
        if self.salt_day != day || self.salt == [0; 32] {
            self.salt_day = day;
            rand::rngs::OsRng.fill_bytes(&mut self.salt);
            self.accounts.retain(|(d, _), _| *d == day);
            self.uploads.retain(|(d, _), _| *d == day);
            self.reports.retain(|(d, _), _| *d == day);
        }
        let mut h = Sha256::new();
        h.update(self.salt);
        h.update(ip.as_bytes());
        data_encoding::HEXLOWER.encode(&h.finalize())
    }

    /// Count a signed request; false when the key is over `max` in the last 60 s.
    pub fn allow_request(&mut self, key: &str, now: i64, max: u32) -> bool {
        self.per_key.allow(key, now, max)
    }

    /// The same for one address, signed or not.
    pub fn allow_address(&mut self, ip_hash: &str, now: i64, max: u32) -> bool {
        self.per_ip.allow(ip_hash, now, max)
    }

    fn daily(&mut self, what: Daily) -> &mut HashMap<(i64, String), u32> {
        match what {
            Daily::Account => &mut self.accounts,
            Daily::Upload => &mut self.uploads,
        }
    }

    /// Take one of today's `max` slots of `who`; false when none is left. Checked and counted
    /// at once, so parallel requests cannot share a slot.
    pub fn reserve(&mut self, what: Daily, who: &str, now: i64, max: u32) -> bool {
        let n = self
            .daily(what)
            .entry((now.div_euclid(DAY), who.to_string()))
            .or_default();
        if *n >= max {
            return false;
        }
        *n += 1;
        true
    }

    /// Give back a slot reserved at `now` by a request that did not succeed.
    pub fn release(&mut self, what: Daily, who: &str, now: i64) {
        if let Some(n) = self
            .daily(what)
            .get_mut(&(now.div_euclid(DAY), who.to_string()))
        {
            *n = n.saturating_sub(1);
        }
    }

    /// Count a report; false when this key is over `max` today.
    pub fn allow_report(&mut self, key: &str, now: i64, max: u32) -> bool {
        let n = self
            .reports
            .entry((now.div_euclid(DAY), key.to_string()))
            .or_default();
        if *n >= max {
            return false;
        }
        *n += 1;
        true
    }

    /// Count a score submission; false when this key is over `max` in the current hour.
    pub fn allow_score(&mut self, key: &str, now: i64, max: u32) -> bool {
        let hour = now.div_euclid(3600);
        self.scores.retain(|(h, _), _| *h == hour);
        let n = self.scores.entry((hour, key.to_string())).or_default();
        if *n >= max {
            return false;
        }
        *n += 1;
        true
    }

    /// True while neither this ip hash nor everybody together has failed too many claims in
    /// the current hour (does not count).
    pub fn claim_allowed(&self, ip_hash: &str, now: i64) -> bool {
        let hour = now.div_euclid(3600);
        let failed = |who: &str| {
            let key = (hour, who.to_string());
            self.claim_failures.get(&key).copied().unwrap_or(0)
        };
        failed(ip_hash) < CLAIM_FAILURES_PER_IP && failed("") < CLAIM_FAILURES_TOTAL
    }

    /// Count one failed link claim.
    pub fn count_claim_failure(&mut self, ip_hash: &str, now: i64) {
        let hour = now.div_euclid(3600);
        self.claim_failures.retain(|(h, _), _| *h == hour);
        for who in [ip_hash, ""] {
            *self
                .claim_failures
                .entry((hour, who.to_string()))
                .or_default() += 1;
        }
    }

    pub fn space_changes_today(&self, key: &str, now: i64) -> u32 {
        self.space_changes
            .get(&(now.div_euclid(DAY), key.to_string()))
            .copied()
            .unwrap_or(0)
    }

    pub fn count_space_change(&mut self, key: &str, now: i64) {
        let day = now.div_euclid(DAY);
        self.space_changes.retain(|(d, _), _| *d == day);
        *self
            .space_changes
            .entry((day, key.to_string()))
            .or_default() += 1;
    }
}

/// Signatures seen recently: a signature reused within the skew window is a replay.
#[derive(Default)]
pub struct ReplayCache {
    seen: HashMap<String, i64>,
    pruned_at: i64,
}

impl ReplayCache {
    /// Record `sig` signed at `time`; false if it was already seen.
    pub fn check_and_insert(&mut self, sig: &str, time: i64, now: i64, window: i64) -> bool {
        // An entry whose time is older than the window can no longer pass the skew check, so
        // it may stay a few seconds more.
        if (now - self.pruned_at).abs() >= PRUNE_EVERY {
            self.pruned_at = now;
            self.seen.retain(|_, t| *t + window >= now);
        }
        if self.seen.contains_key(sig) {
            return false;
        }
        self.seen.insert(sig.to_string(), time);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_replay_cache_is_not_pruned_on_every_request() {
        let mut c = ReplayCache::default();
        assert!(c.check_and_insert("old", 1000, 1000, 300));
        assert!(c.check_and_insert("a", 1300, 1300, 300));
        // "old" has expired, but the last pass was a second ago.
        assert!(c.check_and_insert("b", 1301, 1301, 300));
        assert_eq!(c.seen.len(), 3);
        assert!(!c.check_and_insert("b", 1301, 1302, 300));
        assert!(c.check_and_insert("c", 1305, 1305, 300));
        assert!(!c.seen.contains_key("old"));
    }

    #[test]
    fn a_large_window_table_is_not_pruned_on_every_request() {
        let mut l = Limiter::default();
        for i in 0..=PRUNE_ABOVE {
            assert!(l.allow_request(&i.to_string(), 0, 5));
        }
        assert!(l.allow_request("a", 58, 5));
        assert!(l.allow_request("b", 60, 5));
        assert!(l.per_key.seen.len() > PRUNE_ABOVE, "pruned again after 2 s");
        assert!(l.allow_request("c", 63, 5));
        assert_eq!(l.per_key.seen.len(), 3);
    }

    #[test]
    fn a_window_table_is_bounded() {
        let mut l = Limiter::default();
        for i in 0..MAX_TRACKED {
            assert!(l.allow_request(&i.to_string(), 0, 5));
        }
        assert!(!l.allow_request("one too many", 0, 5));
        assert!(l.allow_request("0", 0, 5), "a known caller goes on");
        assert_eq!(l.per_key.seen.len(), MAX_TRACKED);
        assert!(l.allow_request("later", 61, 5));
    }
}
