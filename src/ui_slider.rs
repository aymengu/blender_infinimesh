//! Pure slider drag math: pixel delta to value, with Shift = fine (10x slower) and Ctrl = snap to step.
#![allow(dead_code)] // wired into Ui::slider by a follow-up issue
//! No GPU or UI state; `Ui::slider` stays display-only until a caller wires this in.

/// Shift divides the drag speed by this factor.
pub(crate) const FINE_DIVISOR: f32 = 10.0;

/// New slider value after dragging `dx` pixels from `start_val`.
/// `width` is the slider track width in pixels (full width = full `range`).
/// Ctrl snaps to multiples of `step` (measured from `range.0`); Shift slows the drag 10x.
/// Result is always inside `range`. Non-finite input never produces NaN: it falls back to the clamped start value.
pub(crate) fn value_from_drag(
    start_val: f32,
    dx: f32,
    width: f32,
    range: (f32, f32),
    step: f32,
    ctrl: bool,
    shift: bool,
) -> f32 {
    let (lo, hi) = if range.0 <= range.1 { range } else { (range.1, range.0) };
    if !lo.is_finite() || !hi.is_finite() {
        return if start_val.is_finite() { start_val } else { 0.0 };
    }
    let start = if start_val.is_finite() { start_val.clamp(lo, hi) } else { lo };
    if !dx.is_finite() || !width.is_finite() || width <= 0.0 {
        return start;
    }
    let speed = if shift { 1.0 / FINE_DIVISOR } else { 1.0 };
    let mut v = start + dx / width * (hi - lo) * speed;
    if ctrl && step.is_finite() && step > 0.0 {
        v = lo + ((v - lo) / step).round() * step;
    }
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        start
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const R: (f32, f32) = (0.0, 10.0);

    #[test]
    fn full_width_drag_spans_range() {
        assert!((value_from_drag(0.0, 100.0, 100.0, R, 1.0, false, false) - 10.0).abs() < 1e-5);
        assert!((value_from_drag(2.0, 25.0, 100.0, R, 1.0, false, false) - 4.5).abs() < 1e-5);
    }

    #[test]
    fn clamps_at_both_ends() {
        assert_eq!(value_from_drag(5.0, 1e6, 100.0, R, 1.0, false, false), 10.0);
        assert_eq!(value_from_drag(5.0, -1e6, 100.0, R, 1.0, false, false), 0.0);
        assert_eq!(value_from_drag(50.0, 0.0, 100.0, R, 1.0, false, false), 10.0);
    }

    #[test]
    fn shift_slows_ten_times() {
        let n = value_from_drag(5.0, 20.0, 100.0, R, 1.0, false, false) - 5.0;
        let f = value_from_drag(5.0, 20.0, 100.0, R, 1.0, false, true) - 5.0;
        assert!((n / f - 10.0).abs() < 1e-4);
    }

    #[test]
    fn ctrl_snaps_to_step() {
        assert_eq!(value_from_drag(0.0, 33.0, 100.0, R, 1.0, true, false), 3.0);
        assert_eq!(value_from_drag(0.0, 37.0, 100.0, R, 1.0, true, false), 4.0);
        assert_eq!(value_from_drag(0.0, 33.0, 100.0, R, 0.5, true, false), 3.5);
        // snap never escapes the range
        assert_eq!(value_from_drag(0.0, 99.0, 100.0, (0.0, 9.7), 2.0, true, false), 9.7);
    }

    #[test]
    fn nan_and_bad_input_are_safe() {
        for v in [
            value_from_drag(f32::NAN, 10.0, 100.0, R, 1.0, true, true),
            value_from_drag(5.0, f32::NAN, 100.0, R, 1.0, false, false),
            value_from_drag(5.0, 10.0, f32::NAN, R, 1.0, false, false),
            value_from_drag(5.0, 10.0, 0.0, R, 1.0, false, false),
            value_from_drag(5.0, f32::INFINITY, 100.0, R, f32::NAN, true, false),
            value_from_drag(5.0, 10.0, 100.0, (f32::NAN, 1.0), 1.0, false, false),
        ] {
            assert!(v.is_finite(), "got {v}");
        }
        assert_eq!(value_from_drag(5.0, f32::NAN, 100.0, R, 1.0, false, false), 5.0);
        assert_eq!(value_from_drag(f32::NAN, 0.0, 100.0, R, 1.0, false, false), 0.0);
    }

    #[test]
    fn reversed_range_is_normalised() {
        assert!((value_from_drag(0.0, 50.0, 100.0, (10.0, 0.0), 1.0, false, false) - 5.0).abs() < 1e-5);
    }
}
