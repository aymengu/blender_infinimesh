//! Perspective/orthographic toggle model (pure logic, no GPU).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Projection {
    #[default]
    Perspective,
    Orthographic,
}

impl Projection {
    /// Numpad 5: flip between perspective and orthographic.
    pub(crate) fn toggled(self) -> Projection {
        match self {
            Projection::Perspective => Projection::Orthographic,
            Projection::Orthographic => Projection::Perspective,
        }
    }

    /// Snapping to an axis view switches to orthographic; other views keep the current mode.
    pub(crate) fn after_axis_snap(self) -> Projection {
        Projection::Orthographic
    }
}

/// Half of the visible height at the target plane for a perspective camera at `dist` with vertical `fov` (radians).
pub(crate) fn ortho_half_height(dist: f32, fov: f32) -> f32 {
    dist * (fov * 0.5).tan()
}

/// Inverse: camera distance whose perspective view shows `half_height` at the target plane.
pub(crate) fn dist_from_half_height(half_height: f32, fov: f32) -> f32 {
    half_height / (fov * 0.5).tan()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_round_trip() {
        let p = Projection::Perspective;
        assert_eq!(p.toggled(), Projection::Orthographic);
        assert_eq!(p.toggled().toggled(), p);
    }

    #[test]
    fn axis_snap_goes_ortho_and_stays() {
        assert_eq!(Projection::Perspective.after_axis_snap(), Projection::Orthographic);
        assert_eq!(Projection::Orthographic.after_axis_snap(), Projection::Orthographic);
    }

    #[test]
    fn equal_visible_height_at_target_plane() {
        let (dist, fov) = (7.5_f32, 1.0_f32);
        let h = ortho_half_height(dist, fov);
        // perspective visible half height at the target plane = dist * tan(fov/2)
        assert!((h - dist * (fov * 0.5).tan()).abs() < 1e-6);
        assert!((dist_from_half_height(h, fov) - dist).abs() < 1e-4);
    }

    #[test]
    fn half_height_scales_linearly_with_distance() {
        let fov = 0.8;
        assert!((ortho_half_height(10.0, fov) - 2.0 * ortho_half_height(5.0, fov)).abs() < 1e-5);
    }
}
