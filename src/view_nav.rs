//! Pure numpad-style view snapping and orbit steps. Camera convention: eye = target + dir * dist with
//! dir = (cos p sin y, sin p, cos p cos y), so yaw 0 / pitch 0 looks down -Z from +Z (front view).
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(crate) const PITCH_MAX: f32 = 1.55;
pub(crate) const ORBIT_STEP: f32 = 15.0 * PI / 180.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AxisView {
    Front,
    Back,
    Right,
    Left,
    Top,
    Bottom,
}

impl AxisView {
    /// Numpad 1/3/7; `opposite` (Ctrl) gives back/left/bottom.
    pub(crate) fn from_numpad(n: u8, opposite: bool) -> Option<AxisView> {
        Some(match (n, opposite) {
            (1, false) => AxisView::Front,
            (1, true) => AxisView::Back,
            (3, false) => AxisView::Right,
            (3, true) => AxisView::Left,
            (7, false) => AxisView::Top,
            (7, true) => AxisView::Bottom,
            _ => return None,
        })
    }
    /// (yaw, pitch) of the camera for this view.
    pub(crate) fn angles(self) -> (f32, f32) {
        match self {
            AxisView::Front => (0.0, 0.0),
            AxisView::Back => (PI, 0.0),
            AxisView::Right => (FRAC_PI_2, 0.0),
            AxisView::Left => (-FRAC_PI_2, 0.0),
            AxisView::Top => (0.0, PITCH_MAX),
            AxisView::Bottom => (0.0, -PITCH_MAX),
        }
    }
}

fn wrap_yaw(y: f32) -> f32 {
    let w = (y + PI).rem_euclid(TAU) - PI;
    if w.is_finite() { w } else { 0.0 }
}

/// Orbit by whole steps: numpad 4/6 = yaw -/+ , 8/2 = pitch +/-. Yaw wraps to [-pi, pi), pitch clamps.
pub(crate) fn orbit_step(yaw: f32, pitch: f32, n: u8, step: f32) -> (f32, f32) {
    match n {
        4 => (wrap_yaw(yaw - step), pitch),
        6 => (wrap_yaw(yaw + step), pitch),
        8 => (yaw, (pitch + step).clamp(-PITCH_MAX, PITCH_MAX)),
        2 => (yaw, (pitch - step).clamp(-PITCH_MAX, PITCH_MAX)),
        _ => (yaw, pitch),
    }
}

/// What a numpad digit does to the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NavAction {
    Snap(AxisView),
    Orbit(u8),
}

/// Numpad digit (+ Ctrl) to camera action: 1/3/7 snap, 4/6/8/2 orbit by one step, others none.
pub(crate) fn nav_action(n: u8, ctrl: bool) -> Option<NavAction> {
    match n {
        4 | 6 | 8 | 2 => Some(NavAction::Orbit(n)),
        _ => AxisView::from_numpad(n, ctrl).map(NavAction::Snap),
    }
}

/// New (yaw, pitch) after applying `a` to the current angles.
pub(crate) fn apply_nav(a: NavAction, yaw: f32, pitch: f32) -> (f32, f32) {
    match a {
        NavAction::Snap(v) => v.angles(),
        NavAction::Orbit(n) => orbit_step(yaw, pitch, n, ORBIT_STEP),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn dir(y: f32, p: f32) -> Vec3 {
        Vec3::new(p.cos() * y.sin(), p.sin(), p.cos() * y.cos())
    }

    #[test]
    fn six_axis_views_point_the_eye_along_axes() {
        let cases = [
            (AxisView::Front, Vec3::Z),
            (AxisView::Back, -Vec3::Z),
            (AxisView::Right, Vec3::X),
            (AxisView::Left, -Vec3::X),
        ];
        for (v, want) in cases {
            let (y, p) = v.angles();
            assert!((dir(y, p) - want).length() < 1e-5, "{v:?}");
        }
        let (y, p) = AxisView::Top.angles();
        assert!(dir(y, p).y > 0.999);
        let (y, p) = AxisView::Bottom.angles();
        assert!(dir(y, p).y < -0.999);
    }

    #[test]
    fn numpad_mapping() {
        assert_eq!(AxisView::from_numpad(1, false), Some(AxisView::Front));
        assert_eq!(AxisView::from_numpad(7, true), Some(AxisView::Bottom));
        assert_eq!(AxisView::from_numpad(3, true), Some(AxisView::Left));
        assert_eq!(AxisView::from_numpad(5, false), None);
    }

    #[test]
    fn orbit_wraps_yaw_and_clamps_pitch() {
        let (y, _) = orbit_step(PI - 0.01, 0.0, 6, ORBIT_STEP);
        assert!(y < 0.0 && y >= -PI);
        let (y, _) = orbit_step(0.0, 0.0, 4, ORBIT_STEP);
        assert!((y + ORBIT_STEP).abs() < 1e-6);
        let (_, p) = orbit_step(0.0, PITCH_MAX - 0.01, 8, ORBIT_STEP);
        assert_eq!(p, PITCH_MAX);
        let (_, p) = orbit_step(0.0, -PITCH_MAX + 0.01, 2, ORBIT_STEP);
        assert_eq!(p, -PITCH_MAX);
        assert_eq!(orbit_step(1.0, 0.5, 5, ORBIT_STEP), (1.0, 0.5));
    }

    #[test]
    fn full_turn_returns_to_start() {
        let mut y = 0.3;
        for _ in 0..24 {
            y = orbit_step(y, 0.0, 6, ORBIT_STEP).0;
        }
        assert!((y - 0.3).abs() < 1e-4);
    }

    #[test]
    fn nav_action_mapping_and_apply() {
        assert_eq!(nav_action(7, true), Some(NavAction::Snap(AxisView::Bottom)));
        assert_eq!(nav_action(6, false), Some(NavAction::Orbit(6)));
        assert_eq!(nav_action(0, false), None);
        assert_eq!(apply_nav(NavAction::Snap(AxisView::Right), 0.2, 0.3), AxisView::Right.angles());
        let (y, p) = apply_nav(NavAction::Orbit(8), 1.0, 0.0);
        assert_eq!(y, 1.0);
        assert!((p - ORBIT_STEP).abs() < 1e-6);
    }
}
