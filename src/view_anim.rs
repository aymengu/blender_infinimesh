//! Smooth view transition (pure logic, no GPU): eases yaw (shortest arc), pitch and dist.
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct View {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewAnim {
    from: View,
    yaw_delta: f32,
    to: View,
    duration: f32,
    t: f32,
}

/// Signed shortest angular difference `to - from` in (-PI, PI].
pub(crate) fn shortest_arc(from: f32, to: f32) -> f32 {
    let mut d = (to - from) % TAU;
    if d > PI {
        d -= TAU;
    } else if d <= -PI {
        d += TAU;
    }
    d
}

/// Smoothstep ease, 0 at 0 and 1 at 1, monotone.
pub(crate) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl ViewAnim {
    pub(crate) fn new(from: View, to: View, duration: f32) -> Self {
        Self { from, yaw_delta: shortest_arc(from.yaw, to.yaw), to, duration: duration.max(0.0), t: 0.0 }
    }

    /// Advance by `dt` seconds; returns the current view and whether the animation is finished.
    pub(crate) fn step(&mut self, dt: f32) -> (View, bool) {
        self.t += dt.max(0.0);
        if self.duration <= 0.0 || self.t >= self.duration {
            self.t = self.duration;
            return (self.to, true);
        }
        let e = ease(self.t / self.duration);
        let v = View {
            yaw: self.from.yaw + self.yaw_delta * e,
            pitch: self.from.pitch + (self.to.pitch - self.from.pitch) * e,
            dist: self.from.dist + (self.to.dist - self.from.dist) * e,
        };
        (v, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(yaw: f32, pitch: f32, dist: f32) -> View {
        View { yaw, pitch, dist }
    }

    #[test]
    fn shortest_arc_wraps() {
        assert!((shortest_arc(3.0, -3.0) - (TAU - 6.0)).abs() < 1e-5);
        assert!((shortest_arc(-3.0, 3.0) + (TAU - 6.0)).abs() < 1e-5);
        assert!((shortest_arc(0.0, 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn crossing_the_seam_takes_short_way() {
        let mut a = ViewAnim::new(v(3.0, 0.0, 1.0), v(-3.0, 0.0, 1.0), 1.0);
        let (mid, _) = a.step(0.5);
        assert!(mid.yaw > 3.0, "yaw should keep increasing through PI, got {}", mid.yaw);
    }

    #[test]
    fn endpoints_exact() {
        let to = v(1.2, 0.4, 9.0);
        let mut a = ViewAnim::new(v(0.0, 0.0, 3.0), to, 0.5);
        let (s, d) = a.step(0.0);
        assert_eq!((s, d), (v(0.0, 0.0, 3.0), false));
        let (e, d) = a.step(10.0);
        assert_eq!((e, d), (to, true));
    }

    #[test]
    fn progress_is_monotone() {
        let mut a = ViewAnim::new(v(0.0, 0.0, 1.0), v(2.0, 1.0, 5.0), 1.0);
        let mut last = v(0.0, 0.0, 1.0);
        for _ in 0..20 {
            let (c, _) = a.step(0.05);
            assert!(c.yaw >= last.yaw && c.pitch >= last.pitch && c.dist >= last.dist);
            last = c;
        }
    }

    #[test]
    fn zero_duration_finishes_immediately() {
        let to = v(1.0, 0.5, 2.0);
        let mut a = ViewAnim::new(v(0.0, 0.0, 1.0), to, 0.0);
        assert_eq!(a.step(0.0), (to, true));
    }
}
