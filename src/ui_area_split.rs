//! Pure area-border drag resize for the left/right side panels (UI units, not physical px).
//! Press on a border starts a drag; the panel width follows the cursor, clamped so each side
//! panel keeps `MIN_SIDE` and the viewport keeps `MIN_VIEW`.

pub(crate) const MIN_SIDE: f32 = 160.0;
pub(crate) const MIN_VIEW: f32 = 200.0;
pub(crate) const GRAB: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct AreaSplit {
    left: Option<f32>,
    right: Option<f32>,
    drag: Option<(Edge, f32, f32)>, // edge, grab x, width at grab
}

impl AreaSplit {
    /// Effective (left, right) widths: user overrides if set, else defaults, always clamped.
    pub(crate) fn widths(&self, ui_w: f32, def_l: f32, def_r: f32) -> (f32, f32) {
        let mut l = self.left.unwrap_or(def_l);
        let mut r = self.right.unwrap_or(def_r);
        l = l.clamp(MIN_SIDE, (ui_w - r - MIN_VIEW).max(MIN_SIDE));
        r = r.clamp(MIN_SIDE, (ui_w - l - MIN_VIEW).max(MIN_SIDE));
        (l, r)
    }

    /// Which border (if any) is under UI-space x.
    pub(crate) fn edge_at(x: f32, ui_w: f32, lw: f32, rw: f32) -> Option<Edge> {
        if (x - lw).abs() <= GRAB {
            Some(Edge::Left)
        } else if (x - (ui_w - rw)).abs() <= GRAB {
            Some(Edge::Right)
        } else {
            None
        }
    }

    pub(crate) fn begin(&mut self, edge: Edge, x: f32, lw: f32, rw: f32) {
        self.drag = Some((edge, x, if edge == Edge::Left { lw } else { rw }));
    }

    pub(crate) fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Update the dragged width for cursor x. No-op when not dragging.
    pub(crate) fn drag_to(&mut self, x: f32, ui_w: f32, lw: f32, rw: f32) {
        let Some((edge, gx, w0)) = self.drag else { return };
        match edge {
            Edge::Left => {
                self.left = Some((w0 + x - gx).clamp(MIN_SIDE, (ui_w - rw - MIN_VIEW).max(MIN_SIDE)));
            }
            Edge::Right => {
                self.right = Some((w0 - (x - gx)).clamp(MIN_SIDE, (ui_w - lw - MIN_VIEW).max(MIN_SIDE)));
            }
        }
    }

    pub(crate) fn end(&mut self) {
        self.drag = None;
    }

    #[allow(dead_code)]
    /// Double-click on a border restores that panel's default width.
    pub(crate) fn reset(&mut self, edge: Edge) {
        match edge {
            Edge::Left => self.left = None,
            Edge::Right => self.right = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_when_untouched() {
        assert_eq!(AreaSplit::default().widths(1600.0, 250.0, 280.0), (250.0, 280.0));
    }

    #[test]
    fn edge_hit_within_grab_only() {
        assert_eq!(AreaSplit::edge_at(252.0, 1600.0, 250.0, 280.0), Some(Edge::Left));
        assert_eq!(AreaSplit::edge_at(1320.0 + 3.0, 1600.0, 250.0, 280.0), Some(Edge::Right));
        assert_eq!(AreaSplit::edge_at(600.0, 1600.0, 250.0, 280.0), None);
    }

    #[test]
    fn left_drag_follows_cursor_and_clamps() {
        let mut s = AreaSplit::default();
        s.begin(Edge::Left, 250.0, 250.0, 280.0);
        s.drag_to(300.0, 1600.0, 250.0, 280.0);
        assert_eq!(s.widths(1600.0, 250.0, 280.0).0, 300.0);
        s.drag_to(10.0, 1600.0, 250.0, 280.0);
        assert_eq!(s.widths(1600.0, 250.0, 280.0).0, MIN_SIDE);
        s.drag_to(5000.0, 1600.0, 250.0, 280.0);
        assert_eq!(s.widths(1600.0, 250.0, 280.0).0, 1600.0 - 280.0 - MIN_VIEW);
    }

    #[test]
    fn right_drag_grows_when_moving_left() {
        let mut s = AreaSplit::default();
        s.begin(Edge::Right, 1320.0, 250.0, 280.0);
        s.drag_to(1270.0, 1600.0, 250.0, 280.0);
        assert_eq!(s.widths(1600.0, 250.0, 280.0).1, 330.0);
    }

    #[test]
    fn drag_inactive_after_end_and_reset_restores_default() {
        let mut s = AreaSplit::default();
        s.begin(Edge::Left, 250.0, 250.0, 280.0);
        s.drag_to(320.0, 1600.0, 250.0, 280.0);
        s.end();
        s.drag_to(400.0, 1600.0, 250.0, 280.0);
        assert_eq!(s.widths(1600.0, 250.0, 280.0).0, 320.0);
        s.reset(Edge::Left);
        assert_eq!(s.widths(1600.0, 250.0, 280.0).0, 250.0);
    }

    #[test]
    fn small_window_keeps_both_sides_at_min() {
        let s = AreaSplit::default();
        let (l, r) = s.widths(500.0, 250.0, 280.0);
        assert!(l >= MIN_SIDE && r >= MIN_SIDE);
    }
}
