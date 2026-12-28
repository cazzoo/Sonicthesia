//! Beams: consecutive eighths and shorter of one beat.

use crate::{
    Base, Event, TPQ,
    rhythm::{COMPOUND_BEAT, is_compound},
};

/// The stretch a beam may cover: the dotted beat in compound time (all of 3/8), else the
/// beat, and a quarter where the beat is shorter than that.
fn group_ticks(time_sig: (u8, u8)) -> u32 {
    if is_compound(time_sig) {
        COMPOUND_BEAT
    } else {
        (TPQ * 4 / u32::from(time_sig.1.max(1))).max(TPQ)
    }
}

/// Give the events of one staff of one bar their beam ids, from `next`.
pub(crate) fn beam(events: &mut [Event], time_sig: (u8, u8), next: &mut u32) {
    let ticks = group_ticks(time_sig);
    let beamable = |e: &Event| {
        !e.heads.is_empty()
            && matches!(
                e.value.base,
                Base::Eighth | Base::Sixteenth | Base::ThirtySecond
            )
    };
    let mut i = 0;
    while i < events.len() {
        let beat = events[i].tick / ticks;
        let mut end = i;
        while end < events.len() && beamable(&events[end]) && events[end].tick / ticks == beat {
            end += 1;
        }
        if end - i > 1 {
            for event in &mut events[i..end] {
                event.beam = Some(*next);
            }
            *next += 1;
        }
        i = end.max(i + 1);
    }
}
