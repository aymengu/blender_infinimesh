//! Pure axis-gizmo model: project the six axis tips for a camera (yaw, pitch), order them back to
//! front for drawing, and hit test a click. Camera convention as in `view_nav`:
//! dir = (cos p sin y, sin p, cos p cos y), eye = target + dir * dist.
use crate::view_nav::AxisView;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tip {
    pub(crate) view: AxisView,
    /// Offset from the gizmo center in px, y up.
    pub(crate) x: f32,
    pub(crate) y: f32,
    /// Positive = toward the camera.
    pub(crate) depth: f32,
}

/// World direction each axis view looks FROM (the tip the gizmo shows): Front = +Z, Right = +X, Top = +Y, ...
fn axis_vec(v: AxisView) -> [f32; 3] {
    match v {
        AxisView::Front => [0.0, 0.0, 1.0],
        AxisView::Back => [0.0, 0.0, -1.0],
        AxisView::Right => [1.0, 0.0, 0.0],
        AxisView::Left => [-1.0, 0.0, 0.0],
        AxisView::Top => [0.0, 1.0, 0.0],
        AxisView::Bottom => [0.0, -1.0, 0.0],
    }
}

const ALL: [AxisView; 6] =
    [AxisView::Front, AxisView::Back, AxisView::Right, AxisView::Left, AxisView::Top, AxisView::Bottom];

/// Tips sorted back to front (draw in order; the last is nearest). `radius` is the tip distance in px.
pub(crate) fn tips(yaw: f32, pitch: f32, radius: f32) -> [Tip; 6] {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let dir = [cp * sy, sp, cp * cy];
    let right = [cy, 0.0, -sy];
    // up = dir x right
    let up = [
        dir[1] * right[2] - dir[2] * right[1],
        dir[2] * right[0] - dir[0] * right[2],
        dir[0] * right[1] - dir[1] * right[0],
    ];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut out = ALL.map(|v| {
        let a = axis_vec(v);
        Tip { view: v, x: dot(a, right) * radius, y: dot(a, up) * radius, depth: dot(a, dir) }
    });
    out.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    out
}

/// Click at (`dx`, `dy`) px from the gizmo center, y up. Nearest tip within `hit_r` wins (front-most on ties).
pub(crate) fn hit(yaw: f32, pitch: f32, radius: f32, hit_r: f32, dx: f32, dy: f32) -> Option<AxisView> {
    let mut best: Option<(f32, AxisView)> = None;
    for t in tips(yaw, pitch, radius).iter().rev() {
        let d = ((t.x - dx).powi(2) + (t.y - dy).powi(2)).sqrt();
        if d <= hit_r && best.map_or(true, |(bd, _)| d < bd - 1e-4) {
            best = Some((d, t.view));
        }
    }
    best.map(|(_, v)| v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_view_tip_positions() {
        let t = tips(0.0, 0.0, 40.0);
        let get = |v| *t.iter().find(|x| x.view == v).unwrap();
        let r = get(AxisView::Right);
        assert!((r.x - 40.0).abs() < 1e-4 && r.y.abs() < 1e-4);
        let top = get(AxisView::Top);
        assert!(top.x.abs() < 1e-4 && (top.y - 40.0).abs() < 1e-4);
        let f = get(AxisView::Front);
        assert!(f.x.abs() < 1e-4 && f.y.abs() < 1e-4 && f.depth > 0.99);
    }

    #[test]
    fn sorted_back_to_front() {
        let t = tips(0.0, 0.0, 40.0);
        assert_eq!(t[0].view, AxisView::Back);
        assert_eq!(t[5].view, AxisView::Front);
        for w in t.windows(2) {
            assert!(w[0].depth <= w[1].depth);
        }
    }

    #[test]
    fn click_on_front_tip_returns_front() {
        assert_eq!(hit(0.0, 0.0, 40.0, 8.0, 0.0, 0.0), Some(AxisView::Front));
        assert_eq!(hit(0.0, 0.0, 40.0, 8.0, 40.0, 0.0), Some(AxisView::Right));
        assert_eq!(hit(0.0, 0.0, 40.0, 8.0, -40.0, 1.0), Some(AxisView::Left));
    }

    #[test]
    fn click_on_empty_returns_none() {
        assert_eq!(hit(0.0, 0.0, 40.0, 8.0, 20.0, 20.0), None);
        assert_eq!(hit(0.0, 0.0, 40.0, 8.0, 200.0, 0.0), None);
    }

    #[test]
    fn yaw_quarter_turn_moves_right_axis_to_front() {
        let t = tips(std::f32::consts::FRAC_PI_2, 0.0, 40.0);
        assert_eq!(t[5].view, AxisView::Right);
    }
}
