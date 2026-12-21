//! Per-widget tweens, pruned when a widget stops drawing.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::id::WidgetId;
use super::input;
use crate::ui::theme::reduce_motion;

#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    target: f32,
    start: f64,
}

#[derive(Default)]
struct Tweens {
    map: HashMap<WidgetId, Tween>,
    touched: HashSet<WidgetId>,
}

thread_local! {
    static TWEENS: RefCell<Tweens> = RefCell::new(Tweens::default());
}

pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn value(tw: &Tween, now: f64, duration_ms: u32) -> f32 {
    if duration_ms == 0 {
        return tw.target;
    }
    let t = ((now - tw.start) * 1000.0 / duration_ms as f64).clamp(0.0, 1.0) as f32;
    tw.from + (tw.target - tw.from) * ease_out_cubic(t)
}

/// Move the value of `id` towards `target` over `duration_ms` (ease-out cubic). The first
/// call for an id starts at `target`. With reduce motion on, it always returns `target`.
/// A change of target restarts from the current value.
pub fn tween(id: WidgetId, target: f32, duration_ms: u32) -> f32 {
    let now = input::now();
    let snap = reduce_motion();
    TWEENS.with_borrow_mut(|t| {
        t.touched.insert(id);
        let tw = t.map.entry(id).or_insert(Tween {
            from: target,
            target,
            start: now,
        });
        if snap {
            *tw = Tween {
                from: target,
                target,
                start: now,
            };
            return target;
        }
        if tw.target != target {
            let current = value(tw, now, duration_ms);
            *tw = Tween {
                from: current,
                target,
                start: now,
            };
        }
        value(tw, now, duration_ms)
    })
}

pub(super) fn begin_frame() {
    TWEENS.with_borrow_mut(|t| t.touched.clear());
}

/// Drop tweens of widgets that were not drawn this frame.
pub(super) fn end_frame() {
    TWEENS.with_borrow_mut(|t| {
        let Tweens { map, touched } = &mut *t;
        map.retain(|id, _| touched.contains(id));
    });
}

pub(super) fn reset() {
    TWEENS.with_borrow_mut(|t| *t = Tweens::default());
}

#[cfg(test)]
pub(super) fn has(id: WidgetId) -> bool {
    TWEENS.with_borrow(|t| t.map.contains_key(&id))
}
