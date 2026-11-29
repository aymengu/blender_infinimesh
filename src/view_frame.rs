//! Pure "frame all / frame selected" math: bounding sphere of a set of spheres and the camera distance that fits it.
use glam::Vec3;

/// Axis-aligned box around `(centre, radius)` spheres, returned as (centre, radius) of its enclosing sphere.
/// Non-finite or empty input gives None.
pub(crate) fn enclosing_sphere(spheres: impl Iterator<Item = (Vec3, f32)>) -> Option<(Vec3, f32)> {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    let mut n = 0usize;
    for (c, r) in spheres {
        if !c.is_finite() || !r.is_finite() || r < 0.0 {
            continue;
        }
        lo = lo.min(c - Vec3::splat(r));
        hi = hi.max(c + Vec3::splat(r));
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let c = (lo + hi) * 0.5;
    Some((c, ((hi - lo) * 0.5).length()))
}

/// Distance from the target at which a sphere of `radius` fits the view (both axes), with a 10% margin.
pub(crate) fn fit_distance(radius: f32, fov_y: f32, aspect: f32) -> f64 {
    if !(radius.is_finite() && radius > 0.0 && fov_y > 0.0 && aspect > 0.0) {
        return 3.0;
    }
    let ty = (fov_y * 0.5).tan();
    let half = ty.min(ty * aspect).atan();
    (radius as f64 * 1.1) / (half as f64).sin()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_4;

    #[test]
    fn unit_cube_of_spheres_encloses_corners() {
        let s = [(Vec3::splat(-1.0), 0.0), (Vec3::splat(1.0), 0.0)];
        let (c, r) = enclosing_sphere(s.into_iter()).unwrap();
        assert!(c.length() < 1e-6);
        assert!((r - 3f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn radius_of_spheres_counts() {
        let (c, r) = enclosing_sphere([(Vec3::ZERO, 2.0)].into_iter()).unwrap();
        assert!(c.length() < 1e-6 && (r - 2.0 * 3f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn empty_and_bad_input() {
        assert!(enclosing_sphere(std::iter::empty()).is_none());
        assert!(enclosing_sphere([(Vec3::new(f32::NAN, 0.0, 0.0), 1.0)].into_iter()).is_none());
    }

    #[test]
    fn fit_distance_square_and_wide() {
        let d = fit_distance(1.0, FRAC_PI_4, 1.0);
        assert!((d - 1.1 / (FRAC_PI_4 * 0.5).sin() as f64).abs() < 1e-4);
        assert!((fit_distance(1.0, FRAC_PI_4, 2.0) - d).abs() < 1e-4); // wide: height limits
        assert!(fit_distance(1.0, FRAC_PI_4, 0.5) > d); // tall: width limits
    }

    #[test]
    fn fit_distance_scales_and_guards() {
        let a = fit_distance(1.0, 1.0, 1.5);
        assert!((fit_distance(4.0, 1.0, 1.5) - 4.0 * a).abs() < 1e-9);
        assert_eq!(fit_distance(0.0, 1.0, 1.5), 3.0);
        assert_eq!(fit_distance(f32::NAN, 1.0, 1.5), 3.0);
    }
}
