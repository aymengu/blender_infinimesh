use crate::*;

/// Quad-budget feedback: coarsen fast when far over budget, slowly when slightly over, refine slowly when well under.
pub(crate) fn next_lod_scale(scale: f32, drawn_quads: f64) -> f32 {
    let f = if drawn_quads > QUAD_BUDGET * 2.0 {
        1.3
    } else if drawn_quads > QUAD_BUDGET {
        1.06
    } else if drawn_quads < QUAD_BUDGET * 0.6 {
        0.92
    } else {
        1.0
    };
    (scale * f).clamp(1.0, 4096.0)
}

/// Screen-space geometric error (px) of a tile drawn at `level` (2^level segments per edge of `edge_px` px) against the
/// finest level `lmax`, which is the reference surface. Chord sagitta model: segment = edge_px / 2^level, error = curv * segment^2 / 8
/// with `curv` the curvature in 1/px (0 = flat). Quadratic, so it drops by 4 per level step; exactly 0 at `level >= lmax`.
/// Pure model for the joint error/stability/cost budget; not wired.
#[allow(dead_code)]
pub(crate) fn tile_error_px(edge_px: f32, level: u32, lmax: u32, curv: f32) -> f32 {
    if level >= lmax || !(edge_px > 0.0) || !(curv > 0.0) {
        return 0.0;
    }
    let seg = edge_px / (2.0f32).powi(level.min(30) as i32);
    curv * seg * seg * 0.125
}

/// Per-edge level with hysteresis. `want` = log2(max(edge_px / target_px, 1)) as in `lv_of` (before the ceil), `prev` = level used
/// for this edge last frame, `band` in levels (>= 0). Plain `lv_of` gives ceil(want); `prev` is kept while it is still within `band`
/// of that choice: prev - 1 - band < want <= prev + band. band 0 equals `lv_of`. Pure in (prev, want, band, cap): two patches sharing
/// an edge get the same level only if they also share `prev`, so a real wiring must store `prev` per edge, never per tile (invariant 3).
/// Not wired.
#[allow(dead_code)]
pub(crate) fn level_with_hysteresis(prev: u32, want: f32, band: f32, cap: u32) -> u32 {
    let w = if want.is_nan() { 0.0 } else { want.max(0.0) };
    let band = if band.is_nan() { 0.0 } else { band.max(0.0) };
    let plain = (w.ceil() as u32).min(cap);
    let p = prev.min(cap);
    let pf = p as f32;
    if w > pf - 1.0 - band && w <= pf + band {
        p
    } else {
        plain
    }
}

/// Popping score between two frames: sum over tiles of `areas_px[i] * |cur[i] - prev[i]|` (screen area in px^2 times the level
/// change), so one level step over a tile scores exactly its area. The three slices are the same tiles in the same order;
/// extra entries in the longer slices are ignored, non-finite or negative areas count as 0. 0 means no visible level change.
/// Pure metric for the HUD and tests; not wired.
#[allow(dead_code)]
pub(crate) fn pop_score(prev_levels: &[u32], cur_levels: &[u32], areas_px: &[f32]) -> f32 {
    let n = prev_levels.len().min(cur_levels.len()).min(areas_px.len());
    let mut sum = 0.0f64;
    for i in 0..n {
        let a = areas_px[i];
        if a.is_finite() && a > 0.0 {
            let d = (cur_levels[i] as i64 - prev_levels[i] as i64).unsigned_abs();
            sum += a as f64 * d as f64;
        }
    }
    sum as f32
}

/// Relative cost model (arbitrary units, only ratios matter) for hardware raster vs a compute visibility-buffer rasteriser.
/// Hardware: per quad `hw_setup` + `hw_px` * shaded pixels, where tiny triangles shade whole 2x2 helper blocks, modelled as
/// a + 2*sqrt(a) + 1 for an area of `a` px^2. Compute: per quad `cs_setup` + `cs_px` * a, plus `cs_fixed` per frame (clear, resolve).
/// Constants are a first estimate to be calibrated with HUD timings (docs/DECISIONS.md); not wired.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct RasterCostModel {
    pub(crate) hw_setup: f64,
    pub(crate) hw_px: f64,
    pub(crate) cs_setup: f64,
    pub(crate) cs_px: f64,
    pub(crate) cs_fixed: f64,
}

#[allow(dead_code)]
impl RasterCostModel {
    pub(crate) const DEFAULT: RasterCostModel = RasterCostModel { hw_setup: 1.0, hw_px: 0.5, cs_setup: 1.2, cs_px: 1.0, cs_fixed: 2.0e4 };

    /// (hardware cost, compute cost) of `quads` quads of average area `avg_quad_px` (px^2). Bad inputs cost 0.
    pub(crate) fn costs(&self, avg_quad_px: f32, quads: f64) -> (f64, f64) {
        if !(avg_quad_px > 0.0) || !avg_quad_px.is_finite() || !(quads > 0.0) || !quads.is_finite() {
            return (0.0, 0.0);
        }
        let a = avg_quad_px as f64;
        let hw = quads * (self.hw_setup + self.hw_px * (a + 2.0 * a.sqrt() + 1.0));
        let cs = quads * (self.cs_setup + self.cs_px * a) + self.cs_fixed;
        (hw, cs)
    }
}

/// True when the compute rasteriser is estimated cheaper than hardware raster for this frame's quads.
#[allow(dead_code)]
pub(crate) fn micro_raster_wins(avg_quad_px: f32, quads: f64, m: &RasterCostModel) -> bool {
    let (hw, cs) = m.costs(avg_quad_px, quads);
    cs < hw
}

/// GPU cull+draw time (ms) the v2 controller steers to when timestamps are available (half of a 60 Hz frame).
pub(crate) const GPU_MS_BUDGET: f32 = 8.0;

/// HUD text for the GPU stage times: `gpu cull 0.12 draw 1.50 ms`, or `gpu n/a` without a measurement (non-finite counts as none).
pub(crate) fn gpu_hud_line(t: Option<(f64, f64)>) -> String {
    match t {
        Some((c, d)) if c.is_finite() && d.is_finite() => format!("gpu cull {:.2} draw {:.2} ms", c, d),
        _ => "gpu n/a".to_string(),
    }
}

#[cfg(test)]
mod gpu_hud_line_tests {
    use super::*;

    #[test]
    pub(crate) fn gpu_hud_line_cases() {
        assert_eq!(gpu_hud_line(None), "gpu n/a");
        assert_eq!(gpu_hud_line(Some((0.123, 1.5))), "gpu cull 0.12 draw 1.50 ms");
        assert_eq!(gpu_hud_line(Some((f64::NAN, 1.0))), "gpu n/a");
    }
}

/// Parameters of `next_lod_scale_v2`. `gpu_ms_budget` 0 turns the GPU-time term off.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct BudgetParams {
    pub(crate) quad_budget: f64,
    pub(crate) gpu_ms_budget: f32,
    /// Largest scale factor per frame when coarsening (> 1) and smallest when refining (< 1): the frame-to-frame rate limit.
    pub(crate) max_coarsen: f32,
    pub(crate) max_refine: f32,
    /// Load ratios in [1 - deadband, 1] leave the scale unchanged.
    pub(crate) deadband: f32,
}

#[allow(dead_code)]
impl BudgetParams {
    pub(crate) const DEFAULT: BudgetParams = BudgetParams { quad_budget: QUAD_BUDGET, gpu_ms_budget: 0.0, max_coarsen: 1.5, max_refine: 0.92, deadband: 0.2 };
}

/// Budget controller v2. Drawn quads fall as 1/scale^2, so the exact correction for a load ratio r = max(quads / budget,
/// gpu_ms / gpu_budget) is sqrt(r / centre), centre = the middle of the deadband. The factor is rate limited per frame
/// (temporal stability) and the result clamped like `next_lod_scale`. Non-finite inputs keep the scale. Wired behind the "Budget controller v2" toggle (key K, default off); gpu_ms is not fed yet (0).
#[allow(dead_code)]
pub(crate) fn next_lod_scale_v2(scale: f32, drawn_quads: f64, gpu_ms: f32, p: &BudgetParams) -> f32 {
    if !scale.is_finite() || !drawn_quads.is_finite() || !(p.quad_budget > 0.0) {
        return scale;
    }
    let mut r = (drawn_quads / p.quad_budget).max(0.0);
    if p.gpu_ms_budget > 0.0 && gpu_ms.is_finite() && gpu_ms > 0.0 {
        r = r.max((gpu_ms / p.gpu_ms_budget) as f64);
    }
    let dead = p.deadband.clamp(0.0, 0.9) as f64;
    if r <= 1.0 && r >= 1.0 - dead {
        return scale.clamp(1.0, 4096.0);
    }
    let centre = 1.0 - dead * 0.5;
    let f = (r.max(1e-6) / centre).sqrt() as f32;
    (scale * f.clamp(p.max_refine, p.max_coarsen)).clamp(1.0, 4096.0)
}

#[cfg(test)]
mod lod_boundary_tests {
    use super::*;

    #[test]
    fn hysteresis_band_edges() {
        // prev 5, band 0.5: kept for 3.5 < want <= 5.5, otherwise ceil(want).
        assert_eq!(level_with_hysteresis(5, 5.5, 0.5, 24), 5);
        assert_eq!(level_with_hysteresis(5, 3.51, 0.5, 24), 5);
        assert_eq!(level_with_hysteresis(5, 3.5, 0.5, 24), 4);
        assert_eq!(level_with_hysteresis(5, 5.51, 0.5, 24), 6);
    }

    #[test]
    fn hysteresis_cap_and_prev_clamp() {
        assert_eq!(level_with_hysteresis(30, 40.0, 0.3, 12), 12);
        assert_eq!(level_with_hysteresis(0, 0.0, 0.0, 0), 0);
        assert_eq!(level_with_hysteresis(9, 2.2, 0.0, 24), 3);
    }

    #[test]
    fn tile_error_known_values_and_clamp() {
        // seg = 64 / 2^2 = 16 px, error = 0.01 * 256 / 8 = 0.32.
        assert!((tile_error_px(64.0, 2, 24, 0.01) - 0.32).abs() < 1e-6);
        assert_eq!(tile_error_px(64.0, 2, 24, -1.0), 0.0);
        assert!(tile_error_px(64.0, 29, 40, 1.0).is_finite());
        assert_eq!(tile_error_px(f32::INFINITY, 40, 24, 1.0), 0.0);
    }
}

/// Displacement texture taps per vertex: the classic path samples position + 4 tangent points (5 x 16 taps), the single-footprint
/// analytic-gradient path one 4x4 footprint (16 taps). Pure helper for the HUD; not wired.
#[allow(dead_code)]
pub(crate) fn disp_taps_per_vertex(single_footprint: bool) -> u32 {
    if single_footprint { 16 } else { 80 }
}

/// HUD text: `disp taps/vtx 80 (x1.0)` for the classic path, `disp taps/vtx 16 (x5.0 fewer)` for the single-footprint path.
#[allow(dead_code)]
pub(crate) fn disp_taps_hud_line(single_footprint: bool) -> String {
    let t = disp_taps_per_vertex(single_footprint);
    if single_footprint {
        format!("disp taps/vtx {} (x{:.1} fewer)", t, 80.0 / t as f32)
    } else {
        format!("disp taps/vtx {} (x1.0)", t)
    }
}

#[cfg(test)]
mod disp_taps_hud_tests {
    use super::*;

    #[test]
    fn taps_and_lines() {
        assert_eq!(disp_taps_per_vertex(false), 80);
        assert_eq!(disp_taps_per_vertex(true), 16);
        assert_eq!(disp_taps_hud_line(false), "disp taps/vtx 80 (x1.0)");
        assert_eq!(disp_taps_hud_line(true), "disp taps/vtx 16 (x5.0 fewer)");
    }
}

/// Health of the node-queue culling pass from the STAT counters (STAT+4 queue full, STAT+5 nodes left after the last round,
/// STAT+3 tiles dropped because a level list was full). Pure; not wired.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QueueHealth {
    Ok,
    ListFull,
    QueueFull,
    RoundsExhausted,
}

/// Priority: a full queue loses nodes (worst, geometry vanishes), then unfinished rounds, then full lists, else Ok.
#[allow(dead_code)]
pub(crate) fn classify_queue(stat4_queue_full: u32, stat5_nodes_left: u32, stat3_dropped: u32) -> QueueHealth {
    if stat4_queue_full > 0 {
        QueueHealth::QueueFull
    } else if stat5_nodes_left > 0 {
        QueueHealth::RoundsExhausted
    } else if stat3_dropped > 0 {
        QueueHealth::ListFull
    } else {
        QueueHealth::Ok
    }
}

/// HUD text for a queue health value.
#[allow(dead_code)]
pub(crate) fn queue_health_line(h: QueueHealth) -> &'static str {
    match h {
        QueueHealth::Ok => "cull queue ok",
        QueueHealth::ListFull => "cull lists full",
        QueueHealth::QueueFull => "cull queue FULL",
        QueueHealth::RoundsExhausted => "cull rounds exhausted",
    }
}

#[cfg(test)]
mod queue_health_tests {
    use super::*;

    #[test]
    fn classify_each_case_and_priority() {
        assert_eq!(classify_queue(0, 0, 0), QueueHealth::Ok);
        assert_eq!(classify_queue(0, 0, 5), QueueHealth::ListFull);
        assert_eq!(classify_queue(0, 3, 5), QueueHealth::RoundsExhausted);
        assert_eq!(classify_queue(1, 3, 5), QueueHealth::QueueFull);
        assert_eq!(classify_queue(2, 0, 0), QueueHealth::QueueFull);
    }

    #[test]
    fn hud_lines_distinct() {
        let all = [QueueHealth::Ok, QueueHealth::ListFull, QueueHealth::QueueFull, QueueHealth::RoundsExhausted];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(queue_health_line(*a), queue_health_line(*b));
            }
        }
        assert_eq!(queue_health_line(QueueHealth::Ok), "cull queue ok");
    }
}

/// Next (rounds, capacity) for the node queue after a frame with health `h`. Grows x2 only on the limiting resource
/// (QueueFull -> capacity, RoundsExhausted -> rounds), never above `max_rounds` / `max_cap`, never shrinks; capacity stays 4-aligned
/// (as `resize_queue` masks with `!3`). Other health values keep the sizes. Pure; not wired.
#[allow(dead_code)]
pub(crate) fn suggest_queue_growth(h: QueueHealth, rounds: u32, cap: u32, max_rounds: u32, max_cap: u32) -> (u32, u32) {
    let max_cap = max_cap & !3;
    match h {
        QueueHealth::QueueFull => ((rounds), (cap.saturating_mul(2).max(4) & !3).min(max_cap).max(cap)),
        QueueHealth::RoundsExhausted => (rounds.saturating_mul(2).max(1).min(max_rounds).max(rounds), cap),
        _ => (rounds, cap),
    }
}

#[cfg(test)]
mod queue_growth_tests {
    use super::*;

    #[test]
    fn grows_only_the_limiting_resource() {
        assert_eq!(suggest_queue_growth(QueueHealth::QueueFull, 6, 1000, 16, 1 << 20), (6, 2000));
        assert_eq!(suggest_queue_growth(QueueHealth::RoundsExhausted, 6, 1000, 16, 1 << 20), (12, 1000));
        assert_eq!(suggest_queue_growth(QueueHealth::Ok, 6, 1000, 16, 1 << 20), (6, 1000));
        assert_eq!(suggest_queue_growth(QueueHealth::ListFull, 6, 1000, 16, 1 << 20), (6, 1000));
    }

    #[test]
    fn clamps_to_limits_and_never_shrinks() {
        assert_eq!(suggest_queue_growth(QueueHealth::QueueFull, 6, 1000, 16, 1500), (6, 1500));
        assert_eq!(suggest_queue_growth(QueueHealth::QueueFull, 6, 2000, 16, 1500), (6, 2000));
        assert_eq!(suggest_queue_growth(QueueHealth::RoundsExhausted, 10, 8, 12, 64), (12, 8));
        assert_eq!(suggest_queue_growth(QueueHealth::RoundsExhausted, 20, 8, 12, 64), (20, 8));
    }

    #[test]
    fn capacity_alignment_and_saturation() {
        let (_, c) = suggest_queue_growth(QueueHealth::QueueFull, 1, 1001, 8, 4099);
        assert_eq!(c % 4, 0);
        assert_eq!(suggest_queue_growth(QueueHealth::QueueFull, 1, u32::MAX, 8, u32::MAX).1, u32::MAX);
        assert_eq!(suggest_queue_growth(QueueHealth::RoundsExhausted, 0, 4, 8, 64).0, 1);
        assert_eq!(suggest_queue_growth(QueueHealth::QueueFull, 1, 0, 8, 64).1, 4);
    }
}

/// Peak number of nodes one queue round can hold: round 0 has `patches` nodes, and each round a fraction `split_fraction`
/// (clamped to [0,1], NaN = 0) of them splits into 4 children, so round r holds patches * (4 * f)^r. Returns the maximum over
/// `rounds` + 1 frontiers, saturating at u64::MAX. Sizing aid for `node_queue_capacity`; pure, not wired.
#[allow(dead_code)]
pub(crate) fn expected_nodes(patches: u32, split_fraction: f32, rounds: u32) -> u64 {
    let f = if split_fraction.is_nan() { 0.0 } else { split_fraction.clamp(0.0, 1.0) } as f64;
    let growth = 4.0 * f;
    let mut cur = patches as f64;
    let mut peak = cur;
    for _ in 0..rounds.min(64) {
        cur *= growth;
        if cur > peak {
            peak = cur;
        }
        if cur == 0.0 {
            break;
        }
    }
    if peak >= u64::MAX as f64 { u64::MAX } else { peak.ceil() as u64 }
}

#[cfg(test)]
mod queue_nodes_tests {
    use super::*;

    #[test]
    fn zero_cases() {
        assert_eq!(expected_nodes(0, 0.5, 10), 0);
        assert_eq!(expected_nodes(1000, 0.0, 10), 1000);
        assert_eq!(expected_nodes(1000, f32::NAN, 10), 1000);
        assert_eq!(expected_nodes(1000, 0.9, 0), 1000);
    }

    #[test]
    fn shrinking_frontier_peaks_at_round_zero() {
        // 4 * 0.25 = 1.0 (flat) and 4 * 0.1 < 1: peak stays the patch count.
        assert_eq!(expected_nodes(240_000, 0.25, 8), 240_000);
        assert_eq!(expected_nodes(240_000, 0.1, 8), 240_000);
    }

    #[test]
    fn growing_frontier_and_monotone() {
        // growth 2.0 (f = 0.5): 100 * 2^3 = 800.
        assert_eq!(expected_nodes(100, 0.5, 3), 800);
        let mut prev = 0;
        for r in 0..10 {
            let v = expected_nodes(100, 0.6, r);
            assert!(v >= prev);
            prev = v;
        }
        let mut prev = 0;
        for p in [1u32, 10, 1000, 100_000] {
            let v = expected_nodes(p, 0.6, 5);
            assert!(v >= prev);
            prev = v;
        }
    }

    #[test]
    fn saturates_and_clamps() {
        assert_eq!(expected_nodes(u32::MAX, 5.0, 64), u64::MAX);
        assert_eq!(expected_nodes(10, 5.0, 2), expected_nodes(10, 1.0, 2));
        assert_eq!(expected_nodes(10, -1.0, 2), 10);
    }
}

/// Extra depth margin (world units) when testing a sphere of `radius` at `dist` against LAST frame's Hi-Z after the camera moved
/// `cam_move` (world units) and turned `cam_rot_rad`: depth can change by the translation, and a turn slides the sphere across
/// Hi-Z texels by about rot * (dist + radius). Conservative (an upper bound), 0 when static, monotone in each input, and 0 for
/// non-finite or negative inputs so a bad value never hides geometry. Pure; not wired.
#[allow(dead_code)]
pub(crate) fn hiz_motion_slack(cam_move: f32, cam_rot_rad: f32, dist: f32, radius: f32) -> f32 {
    let ok = |v: f32| v.is_finite() && v > 0.0;
    let mv = if ok(cam_move) { cam_move } else { 0.0 };
    let rot = if ok(cam_rot_rad) { cam_rot_rad.min(std::f32::consts::PI) } else { 0.0 };
    let d = if ok(dist) { dist } else { 0.0 };
    let r = if ok(radius) { radius } else { 0.0 };
    mv + rot * (d + r)
}

#[cfg(test)]
mod hiz_slack_tests {
    use super::*;

    #[test]
    fn static_camera_has_no_slack() {
        assert_eq!(hiz_motion_slack(0.0, 0.0, 100.0, 5.0), 0.0);
    }

    #[test]
    fn known_value() {
        // 0.5 + 0.1 * (10 + 2) = 1.7
        assert!((hiz_motion_slack(0.5, 0.1, 10.0, 2.0) - 1.7).abs() < 1e-6);
    }

    #[test]
    fn monotone_in_each_input() {
        let base = hiz_motion_slack(0.5, 0.1, 10.0, 2.0);
        assert!(hiz_motion_slack(0.6, 0.1, 10.0, 2.0) > base);
        assert!(hiz_motion_slack(0.5, 0.2, 10.0, 2.0) > base);
        assert!(hiz_motion_slack(0.5, 0.1, 20.0, 2.0) > base);
        assert!(hiz_motion_slack(0.5, 0.1, 10.0, 4.0) > base);
    }

    #[test]
    fn bad_input_is_zero_contribution() {
        assert_eq!(hiz_motion_slack(f32::NAN, f32::INFINITY, -1.0, f32::NAN), 0.0);
        assert!(hiz_motion_slack(1.0, 100.0, 10.0, 0.0).is_finite());
        assert_eq!(hiz_motion_slack(-3.0, -1.0, 5.0, 5.0), 0.0);
    }
}

/// Fraction of Hi-Z-tested patches that phase 1 rejected, or None when nothing was tested. Counts are clamped so the result is in [0, 1].
#[allow(dead_code)]
pub(crate) fn phase2_reject_fraction(tested: u32, rejected: u32) -> Option<f32> {
    if tested == 0 {
        None
    } else {
        Some(rejected.min(tested) as f32 / tested as f32)
    }
}

/// HUD text: `hiz rej 37.5% retest +12`, or `hiz rej n/a` when nothing was tested. `retested_visible` = rejected patches that
/// phase 2 found visible after the Hi-Z rebuild (the popping phase 1 alone would cause). Pure; not wired.
#[allow(dead_code)]
pub(crate) fn phase2_reject_line(tested: u32, rejected: u32, retested_visible: u32) -> String {
    match phase2_reject_fraction(tested, rejected) {
        Some(f) => format!("hiz rej {:.1}% retest +{}", f * 100.0, retested_visible),
        None => "hiz rej n/a".to_string(),
    }
}

#[cfg(test)]
mod phase2_line_tests {
    use super::*;

    #[test]
    fn fraction_cases() {
        assert_eq!(phase2_reject_fraction(0, 5), None);
        assert_eq!(phase2_reject_fraction(8, 3), Some(0.375));
        assert_eq!(phase2_reject_fraction(4, 9), Some(1.0));
        assert_eq!(phase2_reject_fraction(10, 0), Some(0.0));
    }

    #[test]
    fn line_cases() {
        assert_eq!(phase2_reject_line(0, 0, 0), "hiz rej n/a");
        assert_eq!(phase2_reject_line(8, 3, 12), "hiz rej 37.5% retest +12");
        assert_eq!(phase2_reject_line(4, 9, 0), "hiz rej 100.0% retest +0");
    }
}

/// Adaptive phase-2 switch with hysteresis. `signal` = max(camera speed, recent popping score) in any consistent unit.
/// Turns on above `on_thresh`, off below `off_thresh` (`off_thresh <= on_thresh`; swapped values are reordered),
/// and keeps `on` inside the band. A non-finite signal keeps the state. Pure; not wired.
#[allow(dead_code)]
pub(crate) fn phase2_next(on: bool, signal: f32, on_thresh: f32, off_thresh: f32) -> bool {
    if !signal.is_finite() || !on_thresh.is_finite() || !off_thresh.is_finite() {
        return on;
    }
    let (lo, hi) = if off_thresh <= on_thresh { (off_thresh, on_thresh) } else { (on_thresh, off_thresh) };
    if signal > hi {
        true
    } else if signal < lo {
        false
    } else {
        on
    }
}

#[cfg(test)]
mod phase2_adapt_tests {
    use super::*;

    #[test]
    fn switches_at_thresholds() {
        assert!(phase2_next(false, 2.0, 1.0, 0.5));
        assert!(!phase2_next(true, 0.2, 1.0, 0.5));
    }

    #[test]
    fn keeps_state_in_band_and_at_edges() {
        assert!(phase2_next(true, 0.7, 1.0, 0.5));
        assert!(!phase2_next(false, 0.7, 1.0, 0.5));
        assert!(!phase2_next(false, 1.0, 1.0, 0.5));
        assert!(phase2_next(true, 0.5, 1.0, 0.5));
    }

    #[test]
    fn no_chatter_on_noisy_signal() {
        let mut on = false;
        let mut flips = 0;
        for s in [0.4f32, 0.9, 0.6, 0.95, 0.7, 0.55, 0.8] {
            let n = phase2_next(on, s, 1.0, 0.5);
            flips += (n != on) as u32;
            on = n;
        }
        assert_eq!(flips, 0);
    }

    #[test]
    fn bad_input_and_swapped_thresholds() {
        assert!(phase2_next(true, f32::NAN, 1.0, 0.5));
        assert!(!phase2_next(false, 5.0, f32::NAN, 0.5));
        assert!(phase2_next(false, 2.0, 0.5, 1.0));
        assert!(!phase2_next(true, 0.1, 0.5, 1.0));
    }
}
