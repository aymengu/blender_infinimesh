//! Pure checkbox geometry: 16px box, check-mark polyline, hit rect covering box and label.

pub(crate) const BOX: f32 = 16.0;
pub(crate) const LABEL_GAP: f32 = 6.0;

/// Box rect (x, y, w, h) for a row starting at (x, y) with height `row_h`: vertically centred.
pub(crate) fn box_rect(x: f32, y: f32, row_h: f32) -> (f32, f32, f32, f32) {
    (x, y + (row_h - BOX) * 0.5, BOX, BOX)
}

/// Where the label text starts (left edge x).
pub(crate) fn label_x(x: f32) -> f32 {
    x + BOX + LABEL_GAP
}

/// Check-mark polyline (3 points) inside the box; empty when unchecked.
pub(crate) fn check_points(bx: f32, by: f32, on: bool) -> Vec<(f32, f32)> {
    if !on {
        return Vec::new();
    }
    vec![(bx + 3.5, by + 8.5), (bx + 6.5, by + 11.5), (bx + 12.5, by + 4.5)]
}

/// Clickable rect (x, y, w, h): the box plus the label of width `label_w`, full row height.
pub(crate) fn hit_rect(x: f32, y: f32, row_h: f32, label_w: f32) -> (f32, f32, f32, f32) {
    (x, y, BOX + LABEL_GAP + label_w.max(0.0), row_h)
}

pub(crate) fn contains(r: (f32, f32, f32, f32), p: (f32, f32)) -> bool {
    p.0 >= r.0 && p.0 < r.0 + r.2 && p.1 >= r.1 && p.1 < r.1 + r.3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_rect_includes_label() {
        let r = hit_rect(10.0, 100.0, 20.0, 50.0);
        assert!(contains(r, (10.0 + BOX + LABEL_GAP + 40.0, 110.0)));
        assert!(!contains(r, (10.0 + BOX + LABEL_GAP + 50.5, 110.0)));
        assert!(!contains(r, (9.0, 110.0)));
    }

    #[test]
    fn check_points_inside_box_and_empty_when_off() {
        let (bx, by, w, h) = box_rect(5.0, 50.0, 20.0);
        assert_eq!(by, 52.0);
        for (px, py) in check_points(bx, by, true) {
            assert!(px > bx && px < bx + w && py > by && py < by + h);
        }
        assert!(check_points(bx, by, false).is_empty());
    }

    #[test]
    fn label_starts_after_box() {
        assert_eq!(label_x(10.0), 10.0 + BOX + LABEL_GAP);
        assert_eq!(hit_rect(0.0, 0.0, 20.0, -5.0).2, BOX + LABEL_GAP);
    }
}
