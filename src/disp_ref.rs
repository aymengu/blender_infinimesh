//! CPU reference of the displacement sampler in shader.wgsl (`dtex`, `cr4`, `crow`, `disp_tile`).
//! A tile is a (d+1) x (d+1) grid of texels, row-major (`y * (d+1) + x`), sampled with a 4x4 Catmull-Rom footprint (16 taps).
//! Pure logic for tests and later analytic-gradient work; not wired into rendering.
#![allow(dead_code)]

/// Taps per `disp_tile` call (4 rows x 4 texels).
pub(crate) const TAPS_PER_SAMPLE: u32 = 16;

/// Texel fetch with edge clamp, as `dtex`.
pub(crate) fn dtex(tile: &[f32], x: i32, y: i32, d: i32) -> f32 {
    let cx = x.clamp(0, d) as usize;
    let cy = y.clamp(0, d) as usize;
    tile[cy * (d as usize + 1) + cx]
}

/// Catmull-Rom through p1 (t = 0) and p2 (t = 1), as `cr4`.
pub(crate) fn cr4(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
}

fn crow(tile: &[f32], xi: i32, y: i32, d: i32, t: f32) -> f32 {
    cr4(dtex(tile, xi - 1, y, d), dtex(tile, xi, y, d), dtex(tile, xi + 1, y, d), dtex(tile, xi + 2, y, d), t)
}

/// Displacement at `uv` in [0,1]^2 of a tile with `d` cells per edge, times `sc` (= `patch_s`), as `disp_tile`.
pub(crate) fn disp_tile(tile: &[f32], d: u32, sc: f32, uv: [f32; 2]) -> f32 {
    let df = d as f32;
    let fx = uv[0] * df;
    let fy = uv[1] * df;
    let x0 = (fx as u32).min(d - 1);
    let y0 = (fy as u32).min(d - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let (di, xi, yi) = (d as i32, x0 as i32, y0 as i32);
    cr4(
        crow(tile, xi, yi - 1, di, tx),
        crow(tile, xi, yi, di, tx),
        crow(tile, xi, yi + 1, di, tx),
        crow(tile, xi, yi + 2, di, tx),
        ty,
    ) * sc
}

/// d/dt of `cr4`.
pub(crate) fn cr4_d(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    0.5 * (p2 - p0 + t * (2.0 * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) + t * 3.0 * (3.0 * (p1 - p2) + p3 - p0)))
}

/// Taps of `disp_grad`: one 4x4 footprint, shared by value and both derivatives (the shader's position + 4 tangent samples cost 5 x 16).
pub(crate) const GRAD_TAPS: u32 = 16;

/// (value, d/du, d/dv) of `disp_tile` at `uv`, all scaled by `sc`, from one 4x4 footprint. Derivatives are per unit uv
/// (cell-space derivative times `d`). Analytic: exact derivative of the interpolant, so no epsilon and no extra taps.
pub(crate) fn disp_grad(tile: &[f32], d: u32, sc: f32, uv: [f32; 2]) -> (f32, f32, f32) {
    let df = d as f32;
    let fx = uv[0] * df;
    let fy = uv[1] * df;
    let x0 = (fx as u32).min(d - 1);
    let y0 = (fy as u32).min(d - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let (di, xi, yi) = (d as i32, x0 as i32, y0 as i32);
    let mut rv = [0.0f32; 4];
    let mut rd = [0.0f32; 4];
    for k in 0..4 {
        let y = yi - 1 + k as i32;
        let (a, b, c, e) = (dtex(tile, xi - 1, y, di), dtex(tile, xi, y, di), dtex(tile, xi + 1, y, di), dtex(tile, xi + 2, y, di));
        rv[k] = cr4(a, b, c, e, tx);
        rd[k] = cr4_d(a, b, c, e, tx);
    }
    let v = cr4(rv[0], rv[1], rv[2], rv[3], ty) * sc;
    let du = cr4(rd[0], rd[1], rd[2], rd[3], ty) * sc * df;
    let dv = cr4_d(rv[0], rv[1], rv[2], rv[3], ty) * sc * df;
    (v, du, dv)
}

#[cfg(test)]
mod disp_ref_tests {
    use super::*;

    fn tile_from(d: u32, f: impl Fn(f32, f32) -> f32) -> Vec<f32> {
        let s = d as usize + 1;
        let mut t = vec![0.0; s * s];
        for y in 0..s {
            for x in 0..s {
                t[y * s + x] = f(x as f32, y as f32);
            }
        }
        t
    }

    #[test]
    fn exact_at_texel_centres() {
        let d = 8;
        let t = tile_from(d, |x, y| (x * 3.0 + y * y) * 0.01 + (x * y).sin());
        for y in 0..d {
            for x in 0..d {
                let v = disp_tile(&t, d, 1.0, [x as f32 / d as f32, y as f32 / d as f32]);
                assert!((v - t[(y * (d + 1) + x) as usize]).abs() < 1e-5, "{x},{y}");
            }
        }
    }

    #[test]
    fn linear_ramp_reproduced_and_scaled() {
        let d = 16;
        let t = tile_from(d, |x, y| 0.5 * x - 0.25 * y + 2.0);
        for (u, v) in [(0.3f32, 0.4f32), (0.51, 0.77), (0.1, 0.9)] {
            let want = 0.5 * (u * d as f32) - 0.25 * (v * d as f32) + 2.0;
            assert!((disp_tile(&t, d, 1.0, [u, v]) - want).abs() < 1e-4);
            assert!((disp_tile(&t, d, 3.0, [u, v]) - 3.0 * want).abs() < 1e-3);
        }
    }

    #[test]
    fn border_clamps_and_uv_one_is_last_cell() {
        let d = 4;
        let t = tile_from(d, |x, y| x + 10.0 * y);
        assert!((disp_tile(&t, d, 1.0, [1.0, 1.0]) - 44.0).abs() < 1e-4);
        assert!((disp_tile(&t, d, 1.0, [0.0, 0.0])).abs() < 1e-5);
        assert_eq!(dtex(&t, -3, 99, d as i32), t[(d * (d + 1)) as usize]);
    }

    #[test]
    fn cr4_endpoints() {
        assert_eq!(cr4(1.0, 2.0, 3.0, 4.0, 0.0), 2.0);
        assert!((cr4(1.0, 2.0, 3.0, 4.0, 1.0) - 3.0).abs() < 1e-6);
        assert_eq!(TAPS_PER_SAMPLE, 16);
    }

    #[test]
    fn disp_grad_matches_value_and_central_differences() {
        let d = 16;
        let t = tile_from(d, |x, y| (x * 0.37).sin() * 0.5 + (y * 0.21).cos() * 0.3 + x * y * 0.002);
        let h = 1e-3f32;
        for (u, v) in [(0.23f32, 0.41f32), (0.5, 0.5), (0.77, 0.12), (0.31, 0.93)] {
            let (val, du, dv) = disp_grad(&t, d, 1.5, [u, v]);
            assert!((val - disp_tile(&t, d, 1.5, [u, v])).abs() < 1e-6);
            let fu = (disp_tile(&t, d, 1.5, [u + h, v]) - disp_tile(&t, d, 1.5, [u - h, v])) / (2.0 * h);
            let fv = (disp_tile(&t, d, 1.5, [u, v + h]) - disp_tile(&t, d, 1.5, [u, v - h])) / (2.0 * h);
            assert!((du - fu).abs() < 1e-2 * (1.0 + fu.abs()), "du {du} vs {fu}");
            assert!((dv - fv).abs() < 1e-2 * (1.0 + fv.abs()), "dv {dv} vs {fv}");
        }
    }

    #[test]
    fn disp_grad_of_linear_ramp_is_constant() {
        let d = 8;
        let t = tile_from(d, |x, y| 0.5 * x - 0.25 * y);
        let (_, du, dv) = disp_grad(&t, d, 1.0, [0.4, 0.6]);
        assert!((du - 0.5 * d as f32).abs() < 1e-3 && (dv + 0.25 * d as f32).abs() < 1e-3);
        assert_eq!(GRAD_TAPS * 5, 80);
    }
}
