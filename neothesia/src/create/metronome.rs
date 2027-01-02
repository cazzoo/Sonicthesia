//! Metronome click schedule on the same clock as the recorder.

use platform::time::{Duration, Instant};

use super::take::Metre;

/// Seconds between clicks. The count-in and the schedule both use this.
pub fn interval_secs(bpm: f32, metre: Metre) -> f64 {
    60.0 / bpm as f64 * metre.beats_per_bar() as f64 / metre.clicks_per_bar() as f64
}

/// How long the count-in bar lasts: exactly as far before `start` as the schedule puts its
/// first click, so the two never disagree by a rounding step.
pub fn count_in_duration(bpm: f32, metre: Metre) -> Duration {
    Duration::from_secs_f64(metre.clicks_per_bar() as f64 * interval_secs(bpm, metre))
}

/// Clicks with `from <= time < to`. `start` is the first beat after the count-in; the count-in
/// bar before it is included. The bool is true for an accent: click 1 of a bar, plus click 4
/// in 6/8.
pub fn clicks_between(
    start: Instant,
    bpm: f32,
    metre: Metre,
    from: Instant,
    to: Instant,
) -> Vec<(Instant, bool)> {
    let per_bar = metre.clicks_per_bar() as i64;
    let interval = interval_secs(bpm, metre);
    if !(interval.is_finite() && interval > 0.0) {
        return Vec::new();
    }
    let rel = match from.checked_duration_since(start) {
        Some(d) => d.as_secs_f64(),
        None => -start.duration_since(from).as_secs_f64(),
    };
    let first = ((rel / interval).floor() as i64 - 1).max(-per_bar);
    let mut out = Vec::new();
    let mut k = first;
    loop {
        let secs = k as f64 * interval;
        let at = if secs >= 0.0 {
            start.checked_add(Duration::from_secs_f64(secs))
        } else {
            start.checked_sub(Duration::from_secs_f64(-secs))
        };
        let Some(at) = at else {
            k += 1;
            continue;
        };
        if at >= to {
            break;
        }
        if at >= from {
            let n = k.rem_euclid(per_bar);
            let accent = n == 0 || (metre == Metre::SixEight && n == 3);
            out.push((at, accent));
        }
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_accent_and_six_eight() {
        let start = Instant::now() + Duration::from_secs(10);
        let ms = Duration::from_millis;
        // 120 BPM 4/4: a click every 500 ms; the count-in bar is 4 clicks before `start`.
        let c = clicks_between(
            start,
            120.0,
            Metre::FourFour,
            start - ms(2000),
            start + ms(2000),
        );
        assert_eq!(c.len(), 8);
        let accents: Vec<bool> = c.iter().map(|x| x.1).collect();
        assert_eq!(
            accents,
            [true, false, false, false, true, false, false, false]
        );
        assert_eq!(c[4].0, start);
        // Nothing before the count-in bar.
        let c = clicks_between(start, 120.0, Metre::FourFour, start - ms(5000), start);
        assert_eq!(c.len(), 4);
        // 6/8 at 120 BPM: 6 eighths per 1.5 s, accents on clicks 1 and 4.
        let c = clicks_between(start, 120.0, Metre::SixEight, start, start + ms(1500));
        let accents: Vec<bool> = c.iter().map(|x| x.1).collect();
        assert_eq!(accents, [true, false, false, true, false, false]);
        assert_eq!(c[1].0 - c[0].0, ms(250));
        // Range is half open.
        let c = clicks_between(start, 120.0, Metre::TwoFour, start, start + ms(500));
        assert_eq!(c.len(), 1);
    }
}
