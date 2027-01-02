//! Which keys to change, and how fast.

use platform::time::{Duration, Instant};
use std::cmp::Reverse;

use crate::{PluginError, Runner, model::Rgb};

const BYTES_PER_SECOND: f64 = 3000.0;
const BURST_BYTES: f64 = 384.0;
const STEP_TIME: Duration = Duration::from_millis(50);
/// This many steps in a row over [`STEP_TIME`] stop the plug-in: one stalled frame does not.
const SLOW_STEPS: u32 = 20;
/// How long all the calls of one `clear` may run.
const CLEAR_TIME: Duration = Duration::from_millis(250);

/// What the keyboard shows now, plus a byte budget.
pub struct KeyLights {
    shown: [Option<Rgb>; 128],
    /// Bytes we may still send; a long message can take it below zero, to be paid back.
    budget: f64,
    last: Instant,
    /// How long all the calls of one `step` may run.
    time_budget: Duration,
    /// Steps in a row that ran out of time.
    slow_steps: u32,
    /// How long all the calls of one `clear` may run.
    clear_budget: Duration,
}

impl KeyLights {
    pub fn new(now: Instant) -> Self {
        Self {
            shown: [None; 128],
            budget: BURST_BYTES,
            last: now,
            time_budget: STEP_TIME,
            slow_steps: 0,
            clear_budget: CLEAR_TIME,
        }
    }

    /// Send changes towards `wanted`: brightest first, then keys going dark. Stops when the
    /// byte or the time budget is spent and goes on next call, after at least one key. Too many
    /// steps in a row out of time are an error.
    pub fn step(
        &mut self,
        runner: &mut Runner,
        wanted: &[Option<Rgb>; 128],
        now: Instant,
    ) -> Result<Vec<Vec<u8>>, PluginError> {
        let earned = now.duration_since(self.last).as_secs_f64() * BYTES_PER_SECOND;
        self.budget = (self.budget + earned).min(BURST_BYTES);
        self.last = now;

        let mut changed: Vec<u8> = (0..128)
            .filter(|&k| wanted[usize::from(k)] != self.shown[usize::from(k)])
            .collect();
        // Stable, so equally bright keys keep their order. `None` sorts last.
        changed.sort_by_key(|&k| {
            Reverse(wanted[usize::from(k)].map(|c| c.map(u16::from).iter().sum::<u16>()))
        });

        let mut sent = Vec::new();
        let mut before: Vec<(usize, Option<Rgb>)> = Vec::new();
        // Each call has its own limit; many slow ones would still hold the game up.
        let started = Instant::now();
        let mut out_of_time = false;
        let mut failed = None;
        for key in changed {
            if self.budget <= 0.0 {
                break;
            }
            if !before.is_empty() && started.elapsed() >= self.time_budget {
                out_of_time = true;
                break;
            }
            let k = usize::from(key);
            let result = match wanted[k] {
                Some(colour) => runner.light(key, colour),
                None => runner.dark(key),
            };
            let messages = match result {
                Ok(messages) => messages,
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            };
            self.budget -= messages.iter().map(Vec::len).sum::<usize>() as f64;
            before.push((k, self.shown[k]));
            self.shown[k] = wanted[k];
            sent.extend(messages);
        }
        self.slow_steps = if out_of_time { self.slow_steps + 1 } else { 0 };
        if self.slow_steps >= SLOW_STEPS {
            failed = Some(PluginError::new("The lights take too long to work out"));
        }
        if let Some(e) = failed {
            // What this call made is lost, so `clear` must still darken those keys.
            for (k, was) in before {
                self.shown[k] = was.or(self.shown[k]);
            }
            return Err(e);
        }
        Ok(sent)
    }

    /// Every lit key goes dark, without the byte budget. A key the plug-in fails on is skipped;
    /// the error is returned only when nothing could be darkened. Out of time, the script is
    /// not called any more.
    pub fn clear(&mut self, runner: &mut Runner) -> Result<Vec<Vec<u8>>, PluginError> {
        let mut sent = Vec::new();
        let mut failed = None;
        let started = Instant::now();
        for key in 0..128u8 {
            if self.shown[usize::from(key)].take().is_some()
                && started.elapsed() < self.clear_budget
            {
                match runner.dark(key) {
                    Ok(messages) => sent.extend(messages),
                    Err(e) => failed = Some(e),
                }
            }
        }
        match failed {
            Some(e) if sent.is_empty() => Err(e),
            _ => Ok(sent),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Body, LightPlugin, Template};

    fn runner(body: Body) -> Runner {
        Runner::new(&LightPlugin {
            format: 1,
            id: "t".into(),
            name: "T".into(),
            keyboard: String::new(),
            body,
            rules: crate::default_rules(),
        })
        .unwrap()
    }

    fn blocks(t: Template) -> Runner {
        runner(Body::Blocks(t.blocks()))
    }

    fn code(source: &str) -> Runner {
        runner(Body::Code {
            source: source.into(),
            blocks: None,
        })
    }

    fn wanted(keys: &[(usize, Rgb)]) -> [Option<Rgb>; 128] {
        let mut w = [None; 128];
        for &(k, c) in keys {
            w[k] = Some(c);
        }
        w
    }

    const RED: Rgb = [255, 0, 0];
    const WHITE: Rgb = [255, 255, 255];

    #[test]
    fn sends_only_changes() {
        let (mut r, t) = (blocks(Template::OneColour), Instant::now());
        let mut lights = KeyLights::new(t);
        let on = wanted(&[(60, RED)]);
        assert_eq!(lights.step(&mut r, &on, t), Ok(vec![vec![144, 60, 127]]));
        assert_eq!(lights.step(&mut r, &on, t), Ok(vec![]));
        let off = wanted(&[]);
        assert_eq!(lights.step(&mut r, &off, t), Ok(vec![vec![128, 60, 0]]));
        assert_eq!(lights.step(&mut r, &off, t), Ok(vec![]));
    }

    #[test]
    fn a_new_colour_is_sent_again() {
        let (mut r, t) = (blocks(Template::AnyColour), Instant::now());
        let mut lights = KeyLights::new(t);
        lights.step(&mut r, &wanted(&[(60, RED)]), t).unwrap();
        assert_eq!(
            lights.step(&mut r, &wanted(&[(60, WHITE)]), t),
            Ok(vec![vec![240, 125, 60, 127, 127, 127, 247]])
        );
    }

    #[test]
    fn brightest_first_then_darks() {
        let (mut r, t) = (blocks(Template::OneColour), Instant::now());
        let mut lights = KeyLights::new(t);
        lights.step(&mut r, &wanted(&[(10, RED)]), t).unwrap();
        let sent = lights
            .step(&mut r, &wanted(&[(20, RED), (30, WHITE)]), t)
            .unwrap();
        assert_eq!(
            sent,
            [[144, 30, 127], [144, 20, 127], [128, 10, 0]].map(Vec::from)
        );
    }

    #[test]
    fn the_budget_spreads_changes_over_time() {
        let (mut r, t) = (blocks(Template::AnyColour), Instant::now());
        let mut lights = KeyLights::new(t);
        let all = [Some(RED); 128];
        // 7 bytes each: the 55th goes just over the burst of 384.
        assert_eq!(lights.step(&mut r, &all, t).unwrap().len(), 55);
        assert_eq!(lights.step(&mut r, &all, t).unwrap().len(), 0);
        // 3000 bytes a second, one byte owed.
        let later = t + Duration::from_millis(10);
        assert_eq!(lights.step(&mut r, &all, later).unwrap().len(), 5);
        // A long pause gives no more than one burst.
        let later = t + Duration::from_secs(60);
        assert_eq!(lights.step(&mut r, &all, later).unwrap().len(), 55);
        let later = later + Duration::from_secs(1);
        assert_eq!(lights.step(&mut r, &all, later).unwrap().len(), 13);
        assert_eq!(lights.step(&mut r, &all, later).unwrap().len(), 0);
    }

    #[test]
    fn every_key_lit_by_a_rule_arrives_within_the_budget() {
        use crate::{KeyEvent, KeyState, Rule, RuleColour, RuleHand, What, When, apply};
        let rule = Rule {
            when: When::Press,
            hand: RuleHand::Any,
            what: What::Every,
            colour: RuleColour::Hand,
        };
        let event = KeyEvent {
            key: 60,
            state: KeyState::Pressed,
            left: false,
            colour: RED,
        };
        let lit = apply(&[rule], &[event]).lit;
        let (mut r, t) = (blocks(Template::AnyColour), Instant::now());
        let mut lights = KeyLights::new(t);
        let (mut keys, mut bytes) = (Vec::new(), 0);
        for frame in 0..60u64 {
            let at = Duration::from_millis(16 * frame);
            for message in lights.step(&mut r, &lit, t + at).unwrap() {
                bytes += message.len();
                keys.push(message[2]);
            }
            // The last message may go over by its own length.
            assert!(bytes as f64 <= BURST_BYTES + BYTES_PER_SECOND * at.as_secs_f64() + 7.0);
        }
        keys.sort_unstable();
        assert_eq!(
            keys,
            (0..128).collect::<Vec<u8>>(),
            "each key once, all of them"
        );
    }

    #[test]
    fn a_key_that_changed_back_before_its_turn_sends_nothing() {
        let (mut r, t) = (blocks(Template::AnyColour), Instant::now());
        let mut lights = KeyLights::new(t);
        lights.step(&mut r, &[Some(RED); 128], t).unwrap();
        // Keys 55.. never got their turn, so going dark costs them nothing.
        let later = t + Duration::from_secs(1);
        let sent = lights.step(&mut r, &wanted(&[]), later).unwrap();
        assert_eq!(sent.len(), 55);
        assert!(sent.iter().all(|m| m[2] < 55));
    }

    const SLOW: &str = "fn light(key, colour) { send([144, key, 1]); }\nfn dark(key) {}";

    #[test]
    fn a_step_out_of_time_returns_what_it_has_and_goes_on_next_time() {
        let mut r = code(SLOW);
        let t = Instant::now();
        let mut lights = KeyLights::new(t);
        lights.time_budget = Duration::ZERO;
        let on = wanted(&[(1, RED), (2, RED)]);
        assert_eq!(lights.step(&mut r, &on, t), Ok(vec![vec![144, 1, 1]]));
        assert_eq!(lights.step(&mut r, &on, t), Ok(vec![vec![144, 2, 1]]));
        assert_eq!(lights.step(&mut r, &on, t), Ok(vec![]));
    }

    #[test]
    fn only_many_slow_steps_in_a_row_are_an_error() {
        let mut r = code(SLOW);
        let t = Instant::now();
        let mut lights = KeyLights::new(t);
        lights.time_budget = Duration::ZERO;
        let all = [Some(RED); 128];
        for _ in 1..SLOW_STEPS {
            assert_eq!(lights.step(&mut r, &all, t).unwrap().len(), 1);
        }
        // One key left to do: this step is within its time.
        let mut one_left = lights.shown;
        one_left[100] = Some(RED);
        assert_eq!(lights.step(&mut r, &one_left, t).unwrap().len(), 1);
        for _ in 1..SLOW_STEPS {
            assert!(lights.step(&mut r, &all, t).is_ok());
        }
        let e = lights.step(&mut r, &all, t).unwrap_err();
        assert_eq!(e.message, "The lights take too long to work out");
    }

    #[test]
    fn clear_stops_calling_the_script_when_out_of_time() {
        let mut r = code("fn light(key, colour) {}\nfn dark(key) { send([128, key, 0]); }");
        let t = Instant::now();
        let mut lights = KeyLights::new(t);
        lights
            .step(&mut r, &wanted(&[(1, RED), (2, RED)]), t)
            .unwrap();
        lights.clear_budget = Duration::ZERO;
        assert_eq!(lights.clear(&mut r), Ok(vec![]));
        assert_eq!(lights.shown, [None; 128]);
    }

    #[test]
    fn clear_darkens_every_lit_key_without_the_budget() {
        let (mut r, t) = (blocks(Template::AnyColour), Instant::now());
        let mut lights = KeyLights::new(t);
        lights.step(&mut r, &[Some(RED); 128], t).unwrap();
        assert_eq!(lights.step(&mut r, &[Some(RED); 128], t), Ok(vec![]));
        assert_eq!(lights.clear(&mut r).unwrap().len(), 55);
        assert_eq!(lights.clear(&mut r), Ok(vec![]));
    }

    #[test]
    fn after_an_error_clear_still_darkens_every_key_that_may_be_lit() {
        let mut r = code(
            "fn light(key, colour) { if key == 3 { nope(); } send([144, key, 1]); }\n\
             fn dark(key) { if key == 2 { nope(); } send([128, key, 0]); }",
        );
        let t = Instant::now();
        let mut lights = KeyLights::new(t);
        lights
            .step(&mut r, &wanted(&[(1, RED), (2, RED)]), t)
            .unwrap();
        // Key 3 cannot be lit. Then key 2 cannot go dark, and key 1's message is lost with it.
        assert!(
            lights
                .step(&mut r, &wanted(&[(2, RED), (3, RED)]), t)
                .is_err()
        );
        assert!(lights.step(&mut r, &wanted(&[]), t).is_err());
        // Key 2 cannot be darkened, the others still are.
        assert_eq!(lights.clear(&mut r), Ok(vec![vec![128, 1, 0]]));
    }

    #[test]
    fn clear_reports_an_error_when_nothing_could_be_darkened() {
        let mut r = code("fn light(key, colour) {}\nfn dark(key) { nope(); }");
        let t = Instant::now();
        let mut lights = KeyLights::new(t);
        lights.step(&mut r, &wanted(&[(1, RED)]), t).unwrap();
        assert!(lights.clear(&mut r).is_err());
    }
}
