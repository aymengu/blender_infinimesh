//! Pure binding of panel sliders to parameters: ranges, steps, get/set, rect hit test.
use crate::ui_slider::value_from_drag;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SliderId {
    BrushRadius,
    Strength,
    Falloff,
    MaxLevel,
    LodTarget,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SliderVals {
    pub(crate) brush_scr: f32,
    pub(crate) strength: f32,
    pub(crate) falloff: f32,
    pub(crate) lmax: usize,
    pub(crate) lod_px: f32,
}

/// (range, Ctrl-snap step) of a slider; `max_level` is the user-facing level limit.
pub(crate) fn spec(id: SliderId, max_level: usize) -> ((f32, f32), f32) {
    match id {
        SliderId::BrushRadius => ((0.002, 0.5), 0.01),
        SliderId::Strength | SliderId::Falloff => ((0.0, 1.0), 0.05),
        SliderId::MaxLevel => ((1.0, max_level as f32), 1.0),
        SliderId::LodTarget => ((0.5, 20.0), 0.5),
    }
}

pub(crate) fn get(id: SliderId, v: &SliderVals) -> f32 {
    match id {
        SliderId::BrushRadius => v.brush_scr,
        SliderId::Strength => v.strength,
        SliderId::Falloff => v.falloff,
        SliderId::MaxLevel => v.lmax as f32,
        SliderId::LodTarget => v.lod_px,
    }
}

pub(crate) fn set(id: SliderId, v: &mut SliderVals, x: f32, max_level: usize) {
    if !x.is_finite() {
        return;
    }
    let ((lo, hi), _) = spec(id, max_level);
    let x = x.clamp(lo, hi);
    match id {
        SliderId::BrushRadius => v.brush_scr = x,
        SliderId::Strength => v.strength = x,
        SliderId::Falloff => v.falloff = x,
        SliderId::MaxLevel => v.lmax = (x.round() as usize).clamp(1, max_level),
        SliderId::LodTarget => v.lod_px = x,
    }
}

/// Value for a drag that started at `start_val` and moved `dx` px along a `width` px track.
pub(crate) fn drag_value(id: SliderId, start_val: f32, dx: f32, width: f32, ctrl: bool, shift: bool, max_level: usize) -> f32 {
    let (range, step) = spec(id, max_level);
    value_from_drag(start_val, dx, width, range, step, ctrl, shift)
}

pub(crate) type SliderRect = (f32, f32, f32, f32, SliderId);

pub(crate) fn hit(rects: &[SliderRect], m: (f32, f32)) -> Option<SliderRect> {
    rects.iter().copied().find(|r| m.0 >= r.0 && m.0 <= r.0 + r.2 && m.1 >= r.1 && m.1 <= r.1 + r.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vals() -> SliderVals {
        SliderVals { brush_scr: 0.1, strength: 0.5, falloff: 0.5, lmax: 5, lod_px: 4.0 }
    }

    #[test]
    fn set_clamps_and_rounds_level() {
        let mut v = vals();
        set(SliderId::MaxLevel, &mut v, 7.6, 10000);
        assert_eq!(v.lmax, 8);
        set(SliderId::MaxLevel, &mut v, -3.0, 10000);
        assert_eq!(v.lmax, 1);
        set(SliderId::Strength, &mut v, 9.0, 10000);
        assert_eq!(v.strength, 1.0);
        set(SliderId::Strength, &mut v, f32::NAN, 10000);
        assert_eq!(v.strength, 1.0);
    }

    #[test]
    fn drag_full_width_spans_range_and_get_roundtrips() {
        let x = drag_value(SliderId::Falloff, 0.0, 100.0, 100.0, false, false, 10000);
        assert!((x - 1.0).abs() < 1e-6);
        let mut v = vals();
        set(SliderId::LodTarget, &mut v, 12.0, 10000);
        assert_eq!(get(SliderId::LodTarget, &v), 12.0);
        let s = drag_value(SliderId::LodTarget, 4.0, 10.0, 100.0, true, false, 10000);
        assert_eq!(s % 0.5, 0.0);
    }

    #[test]
    fn hit_finds_rect_by_point() {
        let r = [(10.0, 10.0, 100.0, 28.0, SliderId::Strength), (10.0, 50.0, 100.0, 28.0, SliderId::Falloff)];
        assert_eq!(hit(&r, (20.0, 60.0)).unwrap().4, SliderId::Falloff);
        assert!(hit(&r, (20.0, 40.0)).is_none());
    }
}
