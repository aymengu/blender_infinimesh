//! Blender-style UI shell: screen layout, theme colours, lowercase glyphs and widget value math.
//! Clean-room: written from scratch to mimic the look and workflow of Blender's default "Layout" screen;
//! no Blender source or assets are used (see docs/DECISIONS.md, "Blender UI shell").
//! Everything here is pure and unit tested; drawing lives in `bl_draw.rs`.

/// Theme colours (0xRRGGBB), chosen by eye to resemble Blender's default dark theme.
pub(crate) mod th {
    pub const GAP: u32 = 0x161616; // area separators
    pub const TOPBAR: u32 = 0x181818;
    pub const HEADER: u32 = 0x303030;
    pub const EDITOR: u32 = 0x2b2b2b; // outliner / properties background
    pub const PANEL: u32 = 0x3d3d3d;
    pub const PANEL_HEAD: u32 = 0x424242;
    pub const WIDGET: u32 = 0x545454;
    pub const WIDGET_DARK: u32 = 0x282828;
    pub const WIDGET_HOVER: u32 = 0x656565;
    pub const ACTIVE: u32 = 0x4772b3; // selected button / slider fill
    pub const SELECT_ROW: u32 = 0x334d80; // outliner active row
    pub const TEXT: u32 = 0xe6e6e6;
    pub const TEXT_DIM: u32 = 0xa0a0a0;
    pub const TEXT_HI: u32 = 0xffffff;
    pub const VIEWPORT: u32 = 0x393939;
    pub const AXIS_X: u32 = 0xff3352;
    pub const AXIS_Y: u32 = 0x8bdc00;
    pub const AXIS_Z: u32 = 0x2890ff;
    pub const OBJECT: u32 = 0xe8973a; // object icon orange
    pub const MODIFIER: u32 = 0x5a9cff; // modifier icon blue
    pub const DATA: u32 = 0x5ec269; // mesh data icon green
    pub const PLAYHEAD: u32 = 0x4772b3;
}

pub(crate) const TOPBAR_H: f32 = 26.0;
pub(crate) const HEADER_H: f32 = 26.0;
pub(crate) const STATUS_H: f32 = 22.0;
pub(crate) const TIMELINE_H: f32 = 92.0;
pub(crate) const GAP: f32 = 2.0;
pub(crate) const TOOL_W: f32 = 38.0;
pub(crate) const TAB_W: f32 = 30.0;
pub(crate) const ROW_H: f32 = 22.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn r(&self) -> f32 {
        self.x + self.w
    }
    pub fn b(&self) -> f32 {
        self.y + self.h
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.r() && py >= self.y && py < self.b()
    }
    #[allow(dead_code)]
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.r() && o.x < self.r() && self.y < o.b() && o.y < self.b()
    }
}

/// Default "Layout" screen: top bar, 3D viewport (header + region) with timeline below it,
/// outliner and properties editor on the right, status bar at the bottom. Units are UI points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub topbar: Rect,
    pub view3d: Rect,
    pub v3d_header: Rect,
    pub viewport: Rect,
    pub outliner: Rect,
    #[allow(dead_code)]
    pub props: Rect,
    pub props_tabs: Rect,
    pub props_body: Rect,
    pub timeline: Rect,
    pub status: Rect,
}

impl Layout {
    pub fn new(w: f32, h: f32) -> Layout {
        let w = w.max(320.0);
        let h = h.max(240.0);
        let rw = (w * 0.22).clamp(240.0, 360.0).min(w * 0.45);
        let status_y = h - STATUS_H;
        let main_h = status_y - TOPBAR_H;
        let tl_h = TIMELINE_H.min(main_h * 0.3);
        let left_w = w - rw - GAP;
        let tl_y = status_y - tl_h;
        let view3d = Rect::new(0.0, TOPBAR_H, left_w, tl_y - GAP - TOPBAR_H);
        let v3d_header = Rect::new(view3d.x, view3d.y, view3d.w, HEADER_H);
        let viewport = Rect::new(
            view3d.x,
            view3d.y + HEADER_H,
            view3d.w,
            (view3d.h - HEADER_H).max(1.0),
        );
        let rx = w - rw;
        let oh = (main_h * 0.3).clamp(60.0, 260.0);
        let outliner = Rect::new(rx, TOPBAR_H, rw, oh);
        let py = TOPBAR_H + oh + GAP;
        let props = Rect::new(rx, py, rw, status_y - py);
        let props_tabs = Rect::new(props.x, props.y, TAB_W, props.h);
        let props_body = Rect::new(props.x + TAB_W, props.y, props.w - TAB_W, props.h);
        Layout {
            topbar: Rect::new(0.0, 0.0, w, TOPBAR_H),
            view3d,
            v3d_header,
            viewport,
            outliner,
            props,
            props_tabs,
            props_body,
            timeline: Rect::new(0.0, tl_y, left_w, tl_h),
            status: Rect::new(0.0, status_y, w, STATUS_H),
        }
    }

    #[allow(dead_code)]
    pub fn areas(&self) -> [Rect; 6] {
        [
            self.topbar,
            self.view3d,
            self.outliner,
            self.props,
            self.timeline,
            self.status,
        ]
    }
}

/// Properties editor tabs, in display order.
pub(crate) const PROP_TABS: [&str; 6] = ["Tool", "Render", "Output", "Object", "Modifiers", "Data"];
pub(crate) const TAB_TOOL: u32 = 0;
pub(crate) const TAB_RENDER: u32 = 1;
pub(crate) const TAB_OUTPUT: u32 = 2;
pub(crate) const TAB_OBJECT: u32 = 3;
pub(crate) const TAB_MODIFIERS: u32 = 4;
pub(crate) const TAB_DATA: u32 = 5;

/// Sculpt tools shown in the tool shelf: (name, brush_mode id used by brush.wgsl).
pub(crate) const TOOLS: [(&str, u32); 4] = [("Draw", 0), ("Clay", 1), ("Alpha", 2), ("Smooth", 3)];

/// Editor modes in the 3D viewport header mode menu.
pub(crate) const MODES: [&str; 3] = ["Object Mode", "Sculpt Mode", "Cage Deform"];

pub(crate) fn mode_index(sculpt: bool, deform: bool) -> u32 {
    if sculpt {
        1
    } else if deform {
        2
    } else {
        0
    }
}

/// Values a number field can drag. Ranges and scales live in `param_spec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Param {
    Radius,
    Strength,
    Falloff,
    MaxLevel,
    LodTarget,
    Frame,
}

/// (min, max, logarithmic, integer step per nudge click)
pub(crate) fn param_spec(p: Param, max_level: f32) -> (f32, f32, bool, f32) {
    match p {
        Param::Radius => (0.002, 0.5, true, 0.0),
        Param::Strength => (0.05, 10.0, true, 0.0),
        Param::Falloff => (0.0, 1.0, false, 0.0),
        Param::MaxLevel => (0.0, max_level, false, 1.0),
        Param::LodTarget => (0.5, 32.0, true, 0.0),
        Param::Frame => (1.0, FRAME_END as f32, false, 1.0),
    }
}

/// Points of mouse travel that sweep a non-integer field across its whole range.
pub(crate) const DRAG_SPAN: f32 = 300.0;
/// Points of mouse travel per integer step.
pub(crate) const DRAG_STEP_PTS: f32 = 10.0;

/// New value after dragging `dx` UI points. Integer params use `acc` (fractional carry, updated in place).
pub(crate) fn drag_value(p: Param, v: f32, dx: f32, acc: &mut f32, max_level: f32) -> f32 {
    let (lo, hi, log, step) = param_spec(p, max_level);
    if !dx.is_finite() || !v.is_finite() {
        return v.clamp(lo, hi);
    }
    if step > 0.0 {
        *acc += dx / DRAG_STEP_PTS;
        let n = acc.trunc();
        *acc -= n;
        return (v + n * step).clamp(lo, hi);
    }
    if log {
        (v.max(lo) * ((hi / lo).ln() * dx / DRAG_SPAN).exp()).clamp(lo, hi)
    } else {
        (v + (hi - lo) * dx / DRAG_SPAN).clamp(lo, hi)
    }
}

/// Value after clicking a field's < / > arrow (`dir` = -1 or +1): one step for integers, 10% (log) or 5% of range otherwise.
pub(crate) fn nudge_value(p: Param, v: f32, dir: i32, max_level: f32) -> f32 {
    let (lo, hi, log, step) = param_spec(p, max_level);
    let d = dir.signum() as f32;
    let nv = if step > 0.0 {
        v + d * step
    } else if log {
        v * 1.1f32.powf(d)
    } else {
        v + d * (hi - lo) * 0.05
    };
    nv.clamp(lo, hi)
}

/// Slider fill fraction for a value (log params fill logarithmically).
pub(crate) fn param_frac(p: Param, v: f32, max_level: f32) -> f32 {
    let (lo, hi, log, _) = param_spec(p, max_level);
    if hi <= lo {
        return 0.0;
    }
    let f = if log {
        (v.max(lo) / lo).ln() / (hi / lo).ln()
    } else {
        (v - lo) / (hi - lo)
    };
    if f.is_finite() {
        f.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(crate) const FRAME_START: i32 = 1;
pub(crate) const FRAME_END: i32 = 250;
pub(crate) const FPS: f32 = 24.0;

/// Frame shown after `elapsed` seconds of playback started at `from`, wrapping start..=end like Blender's loop playback.
pub(crate) fn play_frame(from: i32, elapsed: f32) -> i32 {
    let len = (FRAME_END - FRAME_START + 1) as i64;
    let adv = (elapsed.max(0.0) * FPS) as i64;
    let off = (from.clamp(FRAME_START, FRAME_END) - FRAME_START) as i64;
    FRAME_START + ((off + adv) % len) as i32
}

/// Timeline ruler: frame under x within the ruler [x0, x0 + w].
pub(crate) fn frame_at(x: f32, x0: f32, w: f32) -> i32 {
    let t = ((x - x0) / w.max(1.0)).clamp(0.0, 1.0);
    (FRAME_START as f32 + t * (FRAME_END - FRAME_START) as f32).round() as i32
}

pub(crate) fn frame_x(f: i32, x0: f32, w: f32) -> f32 {
    x0 + (f - FRAME_START) as f32 / (FRAME_END - FRAME_START) as f32 * w
}

/// Camera yaw/pitch for the six axis views (engine is Y-up; eye = target + dir * dist).
/// 0 front (+Z), 1 back, 2 right (+X), 3 left, 4 top (+Y), 5 bottom.
pub(crate) fn axis_view(i: u32) -> (f32, f32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    match i {
        1 => (PI, 0.0),
        2 => (FRAC_PI_2, 0.0),
        3 => (-FRAC_PI_2, 0.0),
        4 => (0.0, 1.55),
        5 => (0.0, -1.55),
        _ => (0.0, 0.0),
    }
}

/// 5x7 lowercase glyphs (row bits, 0x10 = leftmost column) plus extra punctuation.
pub(crate) fn glyph_extra(c: char) -> Option<[u8; 7]> {
    Some(match c {
        'a' => [0, 0, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
        'b' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E],
        'c' => [0, 0, 0x0E, 0x10, 0x10, 0x11, 0x0E],
        'd' => [0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F],
        'e' => [0, 0, 0x0E, 0x11, 0x1F, 0x10, 0x0E],
        'f' => [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08],
        'g' => [0, 0, 0x0F, 0x11, 0x0F, 0x01, 0x0E],
        'h' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11],
        'i' => [0x04, 0, 0x0C, 0x04, 0x04, 0x04, 0x0E],
        'j' => [0x02, 0, 0x06, 0x02, 0x02, 0x12, 0x0C],
        'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'm' => [0, 0, 0x1A, 0x15, 0x15, 0x11, 0x11],
        'n' => [0, 0, 0x16, 0x19, 0x11, 0x11, 0x11],
        'o' => [0, 0, 0x0E, 0x11, 0x11, 0x11, 0x0E],
        'p' => [0, 0, 0x1E, 0x11, 0x1E, 0x10, 0x10],
        'q' => [0, 0, 0x0F, 0x11, 0x0F, 0x01, 0x01],
        'r' => [0, 0, 0x16, 0x19, 0x10, 0x10, 0x10],
        's' => [0, 0, 0x0F, 0x10, 0x0E, 0x01, 0x1E],
        't' => [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06],
        'u' => [0, 0, 0x11, 0x11, 0x11, 0x13, 0x0D],
        'v' => [0, 0, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'w' => [0, 0, 0x11, 0x11, 0x15, 0x15, 0x0A],
        'x' => [0, 0, 0x11, 0x0A, 0x04, 0x0A, 0x11],
        'y' => [0, 0, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'z' => [0, 0, 0x1F, 0x02, 0x04, 0x08, 0x1F],
        '_' => [0, 0, 0, 0, 0, 0, 0x1F],
        '<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
        '>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
        '=' => [0, 0, 0x1F, 0, 0x1F, 0, 0],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0, 0x04],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0, 0x04],
        '|' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        '\'' => [0x04, 0x04, 0x08, 0, 0, 0, 0],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        '#' => [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
        '*' => [0, 0x04, 0x15, 0x0E, 0x15, 0x04, 0],
        '▸' => [0x08, 0x0C, 0x0E, 0x0F, 0x0E, 0x0C, 0x08],
        '▾' => [0, 0, 0x1F, 0x0E, 0x04, 0, 0],
        '◂' => [0x02, 0x06, 0x0E, 0x1E, 0x0E, 0x06, 0x02],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_areas_tile_without_overlap() {
        for (w, h) in [
            (1920.0, 1080.0),
            (1280.0, 720.0),
            (800.0, 600.0),
            (320.0, 240.0),
            (3840.0, 2160.0),
        ] {
            let l = Layout::new(w, h);
            let a = l.areas();
            for (i, r) in a.iter().enumerate() {
                assert!(r.w > 0.0 && r.h > 0.0, "{w}x{h} area {i} empty: {r:?}");
                assert!(
                    r.x >= 0.0 && r.y >= 0.0 && r.r() <= w + 0.01 && r.b() <= h + 0.01,
                    "{w}x{h} area {i} outside: {r:?}"
                );
                for (j, o) in a.iter().enumerate().skip(i + 1) {
                    assert!(!r.overlaps(o), "{w}x{h} areas {i} and {j} overlap");
                }
            }
            assert!((l.status.b() - h).abs() < 0.01);
            assert!(
                l.viewport.y >= l.v3d_header.b() - 0.01 && l.viewport.b() <= l.view3d.b() + 0.01
            );
            assert!((l.props_tabs.w + l.props_body.w - l.props.w).abs() < 0.01);
            assert!(l.timeline.y > l.view3d.b() && l.timeline.r() <= l.props.x);
        }
    }

    #[test]
    fn right_column_width_is_bounded() {
        assert_eq!(Layout::new(1920.0, 1080.0).props.w, 360.0);
        assert_eq!(Layout::new(1000.0, 700.0).props.w, 240.0);
        assert!(Layout::new(400.0, 300.0).props.w <= 400.0 * 0.45 + 0.01);
    }

    #[test]
    fn drag_is_monotone_clamped_and_reversible() {
        let mut acc = 0.0;
        for p in [
            Param::Radius,
            Param::Strength,
            Param::Falloff,
            Param::LodTarget,
        ] {
            let (lo, hi, _, _) = param_spec(p, 100.0);
            let v0 = (lo + hi) * 0.25;
            let up = drag_value(p, v0, 30.0, &mut acc, 100.0);
            assert!(up > v0, "{p:?}");
            let back = drag_value(p, up, -30.0, &mut acc, 100.0);
            assert!((back - v0).abs() < 1e-3 * hi, "{p:?} {back} vs {v0}");
            assert_eq!(drag_value(p, v0, 1e6, &mut acc, 100.0), hi);
            assert_eq!(drag_value(p, v0, -1e6, &mut acc, 100.0), lo);
            assert_eq!(drag_value(p, v0, f32::NAN, &mut acc, 100.0), v0);
        }
    }

    #[test]
    fn integer_drag_carries_fraction() {
        let mut acc = 0.0;
        let mut v = 5.0;
        for _ in 0..4 {
            v = drag_value(Param::MaxLevel, v, 4.0, &mut acc, 20.0); // 16 pts total = 1 step + 0.6 carry
        }
        assert_eq!(v, 6.0);
        assert!((acc - 0.6).abs() < 1e-5);
        assert_eq!(
            drag_value(Param::MaxLevel, 19.0, 100.0, &mut acc, 20.0),
            20.0
        );
    }

    #[test]
    fn nudge_and_frac() {
        assert_eq!(nudge_value(Param::MaxLevel, 3.0, 1, 10.0), 4.0);
        assert_eq!(nudge_value(Param::MaxLevel, 0.0, -1, 10.0), 0.0);
        assert!((nudge_value(Param::Falloff, 0.5, -1, 10.0) - 0.45).abs() < 1e-6);
        assert!(nudge_value(Param::Radius, 0.1, 1, 10.0) > 0.1);
        assert_eq!(param_frac(Param::Falloff, 0.25, 1.0), 0.25);
        assert_eq!(param_frac(Param::Radius, 0.002, 1.0), 0.0);
        assert!((param_frac(Param::Radius, 0.5, 1.0) - 1.0).abs() < 1e-6);
        assert_eq!(param_frac(Param::MaxLevel, 5.0, 0.0), 0.0);
    }

    #[test]
    fn playback_wraps_and_ruler_round_trips() {
        assert_eq!(play_frame(1, 0.0), 1);
        assert_eq!(play_frame(1, 1.0), 25);
        assert_eq!(play_frame(FRAME_END, 1.0 / FPS), FRAME_START);
        assert_eq!(play_frame(10, -5.0), 10);
        for f in [FRAME_START, 17, 100, FRAME_END] {
            assert_eq!(frame_at(frame_x(f, 40.0, 900.0), 40.0, 900.0), f);
        }
        assert_eq!(frame_at(-100.0, 40.0, 900.0), FRAME_START);
        assert_eq!(frame_at(5000.0, 40.0, 900.0), FRAME_END);
    }

    #[test]
    fn axis_views_look_along_axes() {
        let dir = |(yaw, pitch): (f32, f32)| {
            (
                pitch.cos() * yaw.sin(),
                pitch.sin(),
                pitch.cos() * yaw.cos(),
            )
        };
        let (x, y, z) = dir(axis_view(0));
        assert!(z > 0.99 && x.abs() < 1e-5 && y.abs() < 1e-5);
        assert!(dir(axis_view(2)).0 > 0.99);
        assert!(dir(axis_view(3)).0 < -0.99);
        assert!(dir(axis_view(4)).1 > 0.99);
        assert!(dir(axis_view(5)).1 < -0.99);
    }

    #[test]
    fn every_lowercase_letter_has_a_distinct_glyph() {
        let mut seen = std::collections::HashSet::new();
        for c in 'a'..='z' {
            let g = glyph_extra(c).expect("missing glyph");
            assert!(
                g.iter().any(|&r| r != 0) && g.iter().all(|&r| r < 0x20),
                "{c}"
            );
            assert!(seen.insert(g), "duplicate glyph for {c}");
        }
        assert!(glyph_extra('A').is_none());
    }

    #[test]
    fn mode_index_matches_menu() {
        assert_eq!(MODES[mode_index(false, false) as usize], "Object Mode");
        assert_eq!(MODES[mode_index(true, false) as usize], "Sculpt Mode");
        assert_eq!(MODES[mode_index(false, true) as usize], "Cage Deform");
    }
}
