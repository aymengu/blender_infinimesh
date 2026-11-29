//! Rounded rectangle as non-overlapping horizontal strips (works with the plain rect overlay).

pub(crate) type Rect = (f32, f32, f32, f32);

/// Strips (x, y, w, h) approximating a rounded rect. Radius is clamped to half the shorter side;
/// r <= 0 (or non-finite) gives the plain rect. Corner rows are 1px tall, the middle is one rect.
pub(crate) fn rounded_strips(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Rect> {
    if !(w > 0.0 && h > 0.0) {
        return Vec::new();
    }
    let r = if r.is_finite() { r.clamp(0.0, w.min(h) * 0.5) } else { 0.0 };
    let n = r.floor() as usize;
    if n == 0 {
        return vec![(x, y, w, h)];
    }
    let mut v = Vec::with_capacity(2 * n + 1);
    let inset = |i: usize| {
        let dy = r - (i as f32 + 0.5);
        (r - (r * r - dy * dy).max(0.0).sqrt()).round()
    };
    for i in 0..n {
        let ins = inset(i);
        v.push((x + ins, y + i as f32, w - 2.0 * ins, 1.0));
    }
    let mid_h = h - 2.0 * n as f32;
    if mid_h > 0.0 {
        v.push((x, y + n as f32, w, mid_h));
    }
    for i in (0..n).rev() {
        let ins = inset(i);
        v.push((x + ins, y + h - 1.0 - i as f32, w - 2.0 * ins, 1.0));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(v: &[Rect]) -> f32 {
        v.iter().map(|r| r.2 * r.3).sum()
    }

    #[test]
    fn zero_radius_is_one_rect() {
        assert_eq!(rounded_strips(1.0, 2.0, 30.0, 20.0, 0.0), vec![(1.0, 2.0, 30.0, 20.0)]);
        assert_eq!(rounded_strips(1.0, 2.0, 30.0, 20.0, f32::NAN).len(), 1);
    }

    #[test]
    fn corners_are_cut_but_middle_is_full() {
        let v = rounded_strips(0.0, 0.0, 40.0, 20.0, 4.0);
        assert!(area(&v) < 800.0 && area(&v) > 800.0 - 4.0 * 16.0);
        assert_eq!(v[0].0 > 0.0, true);
        let mid = v.iter().find(|r| r.3 > 1.0).unwrap();
        assert_eq!((mid.0, mid.2), (0.0, 40.0));
    }

    #[test]
    fn strips_stay_inside_and_do_not_overlap() {
        let v = rounded_strips(5.0, 5.0, 30.0, 12.0, 100.0);
        let mut y = 5.0;
        for r in &v {
            assert!(r.0 >= 5.0 && r.0 + r.2 <= 35.0 + 1e-3 && r.2 > 0.0);
            assert!((r.1 - y).abs() < 1e-3);
            y += r.3;
        }
        assert!((y - 17.0).abs() < 1e-3);
    }

    #[test]
    fn degenerate_sizes_are_empty() {
        assert!(rounded_strips(0.0, 0.0, 0.0, 5.0, 2.0).is_empty());
        assert!(rounded_strips(0.0, 0.0, f32::NAN, 5.0, 2.0).is_empty());
    }
}
