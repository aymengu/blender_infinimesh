//! Draws the Blender-style UI shell laid out by `bl_ui.rs`: top bar, 3D viewport header and overlays,
//! sculpt tool shelf, outliner, properties editor, timeline, status bar and drop-down menus.
//! Clean-room implementation; every control drives an existing engine feature.

use super::bl_ui::{self, th, Layout, Param, Rect, HEADER_H, ROW_H, TOOL_W};
use super::*;

pub(crate) struct FrameStats {
    pub fps: f32,
    pub drawn_quads: f64,
    pub model_quads: f64,
    pub per_patch: f64,
    pub grid_pp: f64,
    pub explicit_gb: f64,
    pub mem_mb: f64,
    pub lvl_cnt: [u32; NL],
}

pub(crate) const MENU_FILE: u32 = 0;
pub(crate) const MENU_EDIT: u32 = 1;
pub(crate) const MENU_VIEW: u32 = 2;
pub(crate) const MENU_ADD: u32 = 3;
pub(crate) const MENU_MODE: u32 = 4;
pub(crate) const MENU_SCULPT: u32 = 5;
const MENU_COUNT: usize = 6;

/// One drop-down entry; `action == None` is a separator.
pub(crate) struct Item {
    pub label: &'static str,
    pub key: &'static str,
    pub action: Option<Action>,
}

const fn it(label: &'static str, key: &'static str, a: Action) -> Item {
    Item {
        label,
        key,
        action: Some(a),
    }
}
const SEP: Item = Item {
    label: "",
    key: "",
    action: None,
};

pub(crate) fn menu_items(id: u32) -> Vec<Item> {
    match id {
        MENU_FILE => vec![
            it("Open Sculpt (.mpz)", "F11", Action::LoadMpz),
            it("Save Sculpt (.mpz)", "F10", Action::SaveMpz),
            SEP,
            it("Save Session", "F5", Action::SaveSession),
            it("Load Session", "F9", Action::LoadSession),
            SEP,
            it("Export glTF (1M quads)", "F6", Action::Export1M),
            it("Export glTF (10M quads)", "F7", Action::Export10M),
            it("Export glTF (100M quads)", "F8", Action::Export100M),
            it("Export FBX (1M quads)", "F2", Action::ExportFbx1M),
            it("Export FBX (10M quads)", "F3", Action::ExportFbx10M),
            it("Export FBX (100M quads)", "F4", Action::ExportFbx100M),
        ],
        MENU_EDIT => vec![
            it("Undo", "Ctrl Z", Action::Undo),
            SEP,
            it("Reset Sculpt", "X", Action::ResetSculpt),
        ],
        MENU_VIEW => vec![
            it("Frame All", "Home", Action::ResetView),
            SEP,
            it("Front", "Numpad 1", Action::SnapView(0)),
            it("Back", "Ctrl Numpad 1", Action::SnapView(1)),
            it("Right", "Numpad 3", Action::SnapView(2)),
            it("Left", "Ctrl Numpad 3", Action::SnapView(3)),
            it("Top", "Numpad 7", Action::SnapView(4)),
            it("Bottom", "Ctrl Numpad 7", Action::SnapView(5)),
            SEP,
            it("Solid", "", Action::SetView(0)),
            it("Wireframe", "W", Action::SetView(1)),
            it("LOD Heat Map", "H", Action::SetView(2)),
        ],
        MENU_ADD => vec![it("Sphere", "5", Action::AddSphere)],
        MENU_MODE => vec![
            it(bl_ui::MODES[0], "", Action::SetMode(0)),
            it(bl_ui::MODES[1], "S", Action::SetMode(1)),
            it(bl_ui::MODES[2], "G", Action::SetMode(2)),
        ],
        MENU_SCULPT => vec![
            it("Draw", "", Action::SetBrush(0)),
            it("Clay", "", Action::SetBrush(1)),
            it("Alpha", "", Action::SetBrush(2)),
            it("Smooth", "", Action::SetBrush(3)),
            SEP,
            it("Undo", "Ctrl Z", Action::Undo),
            it("Reset Sculpt", "X", Action::ResetSculpt),
        ],
        _ => vec![],
    }
}

/// Vertical cursor inside a scrolling editor region; rows outside [top, bottom] are skipped.
struct Pane {
    x: f32,
    w: f32,
    y: f32,
    top: f32,
    bottom: f32,
}

impl Pane {
    fn vis(&self, h: f32) -> bool {
        self.y >= self.top - 0.5 && self.y + h <= self.bottom + 0.5
    }
}

fn text_sh(ui: &mut Ui, x: f32, cy: f32, fs: f32, s: &str, col: u32) {
    ui.textc(x + 1.0, cy + 1.0, fs, s, 0x000000);
    ui.textc(x, cy, fs, s, col);
}

fn disc(ui: &mut Ui, cx: f32, cy: f32, r: f32, col: u32, a: f32) {
    let n = (r * 2.0).ceil() as i32;
    for i in 0..n {
        let dy = -r + i as f32 + 0.5;
        let hw = (r * r - dy * dy).max(0.0).sqrt();
        ui.fill(cx - hw, cy + dy - 0.5, hw * 2.0, 1.0, col, a);
    }
}

fn ring(ui: &mut Ui, cx: f32, cy: f32, r: f32, col: u32) {
    for i in 0..24 {
        let a = i as f32 / 24.0 * std::f32::consts::TAU;
        ui.fill(
            cx + a.cos() * r - 0.75,
            cy + a.sin() * r - 0.75,
            1.5,
            1.5,
            col,
            1.0,
        );
    }
}

fn boxed(ui: &mut Ui, r: Rect, col: u32) {
    ui.fill(r.x, r.y, r.w, r.h, col, 1.0);
}

fn button(ui: &mut Ui, r: Rect, label: &str, active: bool, hover: bool, a: Action) {
    let bg = if active {
        th::ACTIVE
    } else if hover {
        th::WIDGET_HOVER
    } else {
        th::WIDGET
    };
    ui.fill(r.x, r.y, r.w, r.h, th::WIDGET_DARK, 1.0);
    ui.fill(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, bg, 1.0);
    let tw = ui.tw(label, 11.0);
    ui.textc(
        r.x + (r.w - tw) / 2.0,
        r.y + r.h / 2.0,
        11.0,
        label,
        if active { th::TEXT_HI } else { th::TEXT },
    );
    ui.hot(r.x, r.y, r.w, r.h, a);
}

impl State {
    pub(crate) fn param_get(&self, p: Param) -> f32 {
        match p {
            Param::Radius => self.brush_scr,
            Param::Strength => self.strength,
            Param::Falloff => self.falloff,
            Param::MaxLevel => self.lmax as f32,
            Param::LodTarget => self.target_px,
            Param::Frame => self.frame as f32,
        }
    }

    pub(crate) fn param_set(&mut self, p: Param, v: f32) {
        match p {
            Param::Radius => self.brush_scr = v,
            Param::Strength => self.strength = v,
            Param::Falloff => self.falloff = v,
            Param::MaxLevel => {
                let nv = v.round().max(0.0) as usize;
                if nv < self.lmax {
                    self.auto_subdiv = false;
                }
                self.lmax = nv.min(MAX_LEVEL);
            }
            Param::LodTarget => self.target_px = v,
            Param::Frame => self.set_frame(v.round() as i32),
        }
    }

    pub(crate) fn set_frame(&mut self, f: i32) {
        self.frame = f.clamp(bl_ui::FRAME_START, bl_ui::FRAME_END);
        if self.play.is_some() {
            self.play = Some((Instant::now(), self.frame));
        }
    }

    pub(crate) fn drag_param(&mut self, dx_pts: f32) {
        if let Some((p, mut acc)) = self.drag {
            let v = drag_value_for(self, p, dx_pts, &mut acc);
            self.param_set(p, v);
            self.drag = Some((p, acc));
        }
    }

    fn panel_open(&self, id: u32) -> bool {
        self.collapsed & (1u64 << (id & 63)) == 0
    }

    /// Collapsible panel header; returns whether the body should be drawn.
    fn panel(&self, ui: &mut Ui, p: &mut Pane, id: u32, title: &str) -> bool {
        let open = self.panel_open(id);
        p.y += 4.0;
        if p.vis(24.0) {
            ui.fill(p.x + 4.0, p.y, p.w - 8.0, 24.0, th::PANEL_HEAD, 1.0);
            ui.textc(
                p.x + 10.0,
                p.y + 12.0,
                10.0,
                if open { "▾" } else { "▸" },
                th::TEXT_DIM,
            );
            ui.textc(p.x + 24.0, p.y + 12.0, 11.0, title, th::TEXT);
            ui.hot(p.x + 4.0, p.y, p.w - 8.0, 24.0, Action::TogglePanel(id));
        }
        p.y += 24.0;
        open
    }

    fn row_bg(ui: &mut Ui, p: &Pane, h: f32) {
        ui.fill(p.x + 4.0, p.y, p.w - 8.0, h, th::PANEL, 1.0);
    }

    fn info(&self, ui: &mut Ui, p: &mut Pane, l: &str, v: &str) {
        if p.vis(ROW_H) {
            Self::row_bg(ui, p, ROW_H);
            ui.textc(p.x + 14.0, p.y + ROW_H / 2.0, 11.0, l, th::TEXT_DIM);
            ui.textr(p.x + p.w - 14.0, p.y + ROW_H / 2.0, 11.0, v, th::TEXT);
        }
        p.y += ROW_H;
    }

    fn check(&self, ui: &mut Ui, p: &mut Pane, l: &str, on: bool, a: Action) {
        if p.vis(ROW_H) {
            Self::row_bg(ui, p, ROW_H);
            let bx = p.x + 14.0;
            let by = p.y + 5.0;
            ui.fill(bx, by, 12.0, 12.0, th::WIDGET_DARK, 1.0);
            ui.fill(
                bx + 1.0,
                by + 1.0,
                10.0,
                10.0,
                if on { th::ACTIVE } else { th::WIDGET },
                1.0,
            );
            if on {
                ui.line(bx + 3.0, by + 6.0, bx + 5.0, by + 8.5, 1.5, th::TEXT_HI);
                ui.line(bx + 5.0, by + 8.5, bx + 9.5, by + 3.0, 1.5, th::TEXT_HI);
            }
            ui.textc(bx + 20.0, p.y + ROW_H / 2.0, 11.0, l, th::TEXT);
            ui.hot(p.x + 4.0, p.y, p.w - 8.0, ROW_H, a);
        }
        p.y += ROW_H;
    }

    /// Number field: slider fill when `slider`, otherwise < > step arrows. Drag anywhere to change.
    fn field(
        &self,
        ui: &mut Ui,
        p: &mut Pane,
        l: &str,
        v: &str,
        prm: Param,
        slider: bool,
        m: (f32, f32),
    ) {
        if p.vis(ROW_H) {
            Self::row_bg(ui, p, ROW_H);
            let r = Rect::new(p.x + 12.0, p.y + 2.0, p.w - 24.0, ROW_H - 4.0);
            let hov = r.contains(m.0, m.1) || self.drag.map(|d| d.0) == Some(prm);
            ui.fill(r.x, r.y, r.w, r.h, th::WIDGET_DARK, 1.0);
            ui.fill(
                r.x + 1.0,
                r.y + 1.0,
                r.w - 2.0,
                r.h - 2.0,
                if hov { th::WIDGET_HOVER } else { th::WIDGET },
                1.0,
            );
            let cy = r.y + r.h / 2.0;
            if slider {
                let f = bl_ui::param_frac(prm, self.param_get(prm), MAX_LEVEL as f32);
                ui.fill(
                    r.x + 1.0,
                    r.y + 1.0,
                    (r.w - 2.0) * f,
                    r.h - 2.0,
                    th::ACTIVE,
                    1.0,
                );
                ui.textc(r.x + 8.0, cy, 11.0, l, th::TEXT);
                ui.textr(r.r() - 8.0, cy, 11.0, v, th::TEXT_HI);
                ui.hot(r.x, r.y, r.w, r.h, Action::Drag(prm));
            } else {
                ui.hot(r.x, r.y, r.w, r.h, Action::Drag(prm));
                ui.textc(r.x + 18.0, cy, 11.0, l, th::TEXT);
                ui.textr(r.r() - 18.0, cy, 11.0, v, th::TEXT_HI);
                if hov {
                    ui.textc(r.x + 5.0, cy, 10.0, "<", th::TEXT);
                    ui.textr(r.r() - 5.0, cy, 10.0, ">", th::TEXT);
                }
                ui.hot(r.x, r.y, 14.0, r.h, Action::Nudge(prm, -1));
                ui.hot(r.r() - 14.0, r.y, 14.0, r.h, Action::Nudge(prm, 1));
            }
        }
        p.y += ROW_H;
    }

    /// Row of equal-width buttons: (label, active, action).
    fn buttons_row(
        &self,
        ui: &mut Ui,
        p: &mut Pane,
        items: &[(&str, bool, Action)],
        m: (f32, f32),
    ) {
        if p.vis(ROW_H + 4.0) {
            Self::row_bg(ui, p, ROW_H + 4.0);
            let n = items.len().max(1) as f32;
            let w = (p.w - 24.0 - (n - 1.0) * 2.0) / n;
            for (i, (l, on, a)) in items.iter().enumerate() {
                let r = Rect::new(p.x + 12.0 + i as f32 * (w + 2.0), p.y + 2.0, w, ROW_H);
                button(ui, r, l, *on, r.contains(m.0, m.1), *a);
            }
        }
        p.y += ROW_H + 4.0;
    }

    fn bar(&self, ui: &mut Ui, p: &mut Pane, l: &str, n: u64, frac: f32, col: u32) {
        let h = ROW_H + 4.0;
        if p.vis(h) {
            Self::row_bg(ui, p, h);
            ui.textc(p.x + 14.0, p.y + 9.0, 10.0, l, th::TEXT_DIM);
            ui.textr(p.x + p.w - 14.0, p.y + 9.0, 10.0, &commas(n), th::TEXT);
            let bw = p.w - 28.0;
            ui.fill(p.x + 14.0, p.y + 18.0, bw, 3.0, th::WIDGET_DARK, 1.0);
            ui.fill(
                p.x + 14.0,
                p.y + 18.0,
                bw * if frac.is_finite() {
                    frac.clamp(0.0, 1.0)
                } else {
                    0.0
                },
                3.0,
                col,
                1.0,
            );
        }
        p.y += h;
    }

    /// Draws the whole shell. `m` is the mouse in UI points. Must run after the viewport overlays it covers.
    pub(crate) fn draw_blender(&mut self, ui: &mut Ui, l: &Layout, f: &FrameStats) {
        let m = (self.mouse.0 / ui.k, self.mouse.1 / ui.k);
        let mut anchors = [(0.0f32, 0.0f32); MENU_COUNT];
        self.draw_viewport_overlays(ui, l, f, m);
        if self.sculpt {
            self.draw_toolbar(ui, l, m);
        }
        self.draw_v3d_header(ui, l, m, &mut anchors);
        self.draw_topbar(ui, l, m, &mut anchors);
        self.draw_outliner(ui, l, m);
        self.draw_props(ui, l, f, m);
        self.draw_timeline(ui, l, m);
        self.draw_status(ui, l, f);
        // area separators
        let sy = l.status.y;
        ui.fill(
            l.view3d.r(),
            l.topbar.b(),
            bl_ui::GAP,
            sy - l.topbar.b(),
            th::GAP,
            1.0,
        );
        ui.fill(
            l.outliner.x,
            l.outliner.b(),
            l.outliner.w,
            bl_ui::GAP,
            th::GAP,
            1.0,
        );
        ui.fill(0.0, l.view3d.b(), l.view3d.w, bl_ui::GAP, th::GAP, 1.0);
        if let Some(id) = self.open_menu {
            self.draw_menu(ui, l, id, anchors[(id as usize).min(MENU_COUNT - 1)], m);
        }
    }

    fn draw_viewport_overlays(&mut self, ui: &mut Ui, l: &Layout, f: &FrameStats, m: (f32, f32)) {
        let v = l.viewport;
        let x = v.x + if self.sculpt { TOOL_W + 18.0 } else { 12.0 };
        let mut y = v.y + 14.0;
        let lines = [
            ("User Perspective".to_string(), th::TEXT),
            (
                format!("({}) Collection | {}", self.frame, self.mesh_label),
                th::TEXT,
            ),
        ];
        for (s, c) in lines.iter() {
            text_sh(ui, x, y, 11.0, s, *c);
            y += 15.0;
        }
        y += 6.0;
        let pc = self.mesh.patch_count as f64;
        let stats = [
            ("Patches", human_words(pc)),
            ("Model quads", human_words(f.model_quads)),
            ("Drawn quads", human_words(f.drawn_quads)),
            (
                "Throughput",
                format!("{} quads/s", human_words(f.drawn_quads * f.fps as f64)),
            ),
            ("FPS", format!("{:.1} ({:.2} ms)", f.fps, self.ema * 1000.0)),
            (
                "Worst 1s frame",
                format!("{:.1} ms", self.worst_shown * 1000.0),
            ),
        ];
        for (k, val) in stats.iter() {
            text_sh(ui, x, y, 11.0, k, th::TEXT);
            text_sh(ui, x + 110.0, y, 11.0, val, th::TEXT);
            y += 15.0;
        }
        y += 4.0;
        let diag = [
            encode_hud_line(&self.pass_times),
            gpu_hud_line(self.gpu_timer.as_ref().and_then(|t| t.last)),
            sage_mode_hud_line(self.sage_mode),
            self.sage_caps_st
                .hud(self.sage_caps_on, self.mesh.patch_count as usize),
        ];
        for s in diag.iter() {
            text_sh(ui, x, y, 10.0, s, th::TEXT_DIM);
            y += 14.0;
        }

        // navigation gizmo (top right): click a ball to look along that axis
        if v.w < 200.0 || v.h < 160.0 {
            return;
        }
        let (cx, cy, rad) = (v.r() - 56.0, v.y + 60.0, 40.0f32);
        let hov = (m.0 - cx).powi(2) + (m.1 - cy).powi(2) < rad * rad;
        if hov {
            disc(ui, cx, cy, rad, 0xffffff, 0.08);
        }
        let (cr, cu) = self.cam.basis();
        let fwd = -self.cam.dir();
        // (axis, colour, label, view for +end, view for -end)
        let axes = [
            (Vec3::X, th::AXIS_X, "X", 2u32, 3u32),
            (Vec3::Y, th::AXIS_Y, "Y", 4, 5),
            (Vec3::Z, th::AXIS_Z, "Z", 0, 1),
        ];
        let mut balls: Vec<(f32, f32, f32, u32, &str, u32, bool)> = Vec::new();
        for (a, col, lab, vp, vn) in axes {
            for (sgn, view) in [(1.0f32, vp), (-1.0, vn)] {
                let d = a * sgn;
                let ex = cx + d.dot(cr) * rad * 0.78;
                let ey = cy - d.dot(cu) * rad * 0.78;
                balls.push((d.dot(fwd), ex, ey, col, lab, view, sgn > 0.0));
            }
        }
        balls.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, ex, ey, col, lab, view, pos) in balls {
            if pos {
                ui.line(cx, cy, ex, ey, 2.0, col);
                disc(ui, ex, ey, 9.0, col, 1.0);
                let tw = ui.tw(lab, 10.0);
                ui.textc(ex - tw / 2.0, ey, 10.0, lab, 0x101010);
                ui.hot(ex - 9.0, ey - 9.0, 18.0, 18.0, Action::SnapView(view));
            } else {
                disc(ui, ex, ey, 7.0, col, 0.45);
                ui.hot(ex - 7.0, ey - 7.0, 14.0, 14.0, Action::SnapView(view));
            }
        }
        // frame-all button under the gizmo
        let r = Rect::new(cx - 12.0, cy + rad + 10.0, 24.0, 24.0);
        let h = r.contains(m.0, m.1);
        disc(
            ui,
            r.x + 12.0,
            r.y + 12.0,
            12.0,
            if h { th::WIDGET_HOVER } else { th::HEADER },
            0.8,
        );
        ring(ui, r.x + 12.0, r.y + 12.0, 6.0, th::TEXT);
        ui.hot(r.x, r.y, r.w, r.h, Action::ResetView);
    }

    fn draw_toolbar(&mut self, ui: &mut Ui, l: &Layout, m: (f32, f32)) {
        let v = l.viewport;
        let n = bl_ui::TOOLS.len() as f32;
        let bx = v.x + 6.0;
        let by = v.y + 8.0;
        ui.fill(bx, by, TOOL_W, n * 34.0 + 6.0, th::HEADER, 0.92);
        for (i, (name, id)) in bl_ui::TOOLS.iter().enumerate() {
            let r = Rect::new(bx + 4.0, by + 4.0 + i as f32 * 34.0, TOOL_W - 8.0, 30.0);
            let on = self.brush_mode == *id;
            let hov = r.contains(m.0, m.1);
            if on || hov {
                boxed(ui, r, if on { th::ACTIVE } else { th::WIDGET_HOVER });
            }
            let col = if on { th::TEXT_HI } else { th::TEXT };
            if *id < 3 {
                ui.icon(*id as usize, r.x + (r.w - 20.0) / 2.0, r.y + 5.0, col);
            } else {
                ring(ui, r.x + r.w / 2.0, r.y + 15.0, 8.0, col);
                ring(ui, r.x + r.w / 2.0, r.y + 15.0, 4.0, col);
            }
            ui.hot(r.x, r.y, r.w, r.h, Action::SetBrush(*id));
            if hov {
                let tw = ui.tw(name, 11.0) + 12.0;
                ui.fill(r.r() + 10.0, r.y + 5.0, tw, 20.0, th::TOPBAR, 0.95);
                ui.textc(r.r() + 16.0, r.y + 15.0, 11.0, name, th::TEXT);
            }
        }
    }

    /// Menu title in a header; opens its menu on click and follows the mouse while another menu is open.
    fn menu_title(
        &mut self,
        ui: &mut Ui,
        x: f32,
        y: f32,
        label: &str,
        id: u32,
        m: (f32, f32),
        anchors: &mut [(f32, f32); MENU_COUNT],
    ) -> f32 {
        let w = ui.tw(label, 11.0) + 16.0;
        let r = Rect::new(x, y + 3.0, w, HEADER_H - 6.0);
        let hov = r.contains(m.0, m.1);
        if hov && self.open_menu.is_some() && self.open_menu != Some(id) {
            self.open_menu = Some(id);
        }
        if hov || self.open_menu == Some(id) {
            boxed(ui, r, th::WIDGET_HOVER);
        }
        ui.textc(x + 8.0, y + HEADER_H / 2.0, 11.0, label, th::TEXT);
        ui.hot(r.x, r.y, r.w, r.h, Action::OpenMenu(id));
        anchors[id as usize] = (x, y + HEADER_H);
        w + 2.0
    }

    fn draw_topbar(
        &mut self,
        ui: &mut Ui,
        l: &Layout,
        m: (f32, f32),
        anchors: &mut [(f32, f32); MENU_COUNT],
    ) {
        let t = l.topbar;
        boxed(ui, t, th::TOPBAR);
        let mut x = 8.0;
        x += self.menu_title(ui, x, t.y, "File", MENU_FILE, m, anchors);
        x += self.menu_title(ui, x, t.y, "Edit", MENU_EDIT, m, anchors);
        x += 18.0;
        let cur = if self.sculpt { 1 } else { 0 };
        for (i, name) in ["Layout", "Sculpting"].iter().enumerate() {
            let w = ui.tw(name, 11.0) + 24.0;
            let r = Rect::new(x, t.y + 3.0, w, t.h - 3.0);
            let hov = r.contains(m.0, m.1);
            if i == cur {
                boxed(ui, r, th::HEADER);
            } else if hov {
                boxed(ui, r, 0x262626);
            }
            ui.textc(
                x + 12.0,
                t.y + t.h / 2.0 + 1.0,
                11.0,
                name,
                if i == cur { th::TEXT_HI } else { th::TEXT_DIM },
            );
            ui.hot(r.x, r.y, r.w, r.h, Action::SetMode(i as u32));
            x += w + 2.0;
        }
        let gpu = self.gpu_name.clone();
        ui.textr(t.r() - 10.0, t.y + t.h / 2.0, 10.0, &gpu, th::TEXT_DIM);
    }

    fn draw_v3d_header(
        &mut self,
        ui: &mut Ui,
        l: &Layout,
        m: (f32, f32),
        anchors: &mut [(f32, f32); MENU_COUNT],
    ) {
        let h = l.v3d_header;
        boxed(ui, h, th::HEADER);
        // editor-type icon: small cube outline
        let (ix, iy) = (h.x + 10.0, h.y + 7.0);
        for (a, b) in [
            ((0.0, 3.0), (9.0, 3.0)),
            ((9.0, 3.0), (9.0, 12.0)),
            ((9.0, 12.0), (0.0, 12.0)),
            ((0.0, 12.0), (0.0, 3.0)),
            ((0.0, 3.0), (3.0, 0.0)),
            ((9.0, 3.0), (12.0, 0.0)),
            ((3.0, 0.0), (12.0, 0.0)),
            ((12.0, 0.0), (12.0, 9.0)),
            ((12.0, 9.0), (9.0, 12.0)),
        ] {
            ui.line(ix + a.0, iy + a.1, ix + b.0, iy + b.1, 1.0, th::TEXT);
        }
        let mut x = h.x + 34.0;
        // mode drop-down
        let mode = bl_ui::MODES[bl_ui::mode_index(self.sculpt, self.deform) as usize];
        let mw = ui.tw(mode, 11.0) + 30.0;
        let r = Rect::new(x, h.y + 3.0, mw, h.h - 6.0);
        let hov = r.contains(m.0, m.1);
        button(
            ui,
            r,
            "",
            false,
            hov || self.open_menu == Some(MENU_MODE),
            Action::OpenMenu(MENU_MODE),
        );
        ui.textc(x + 8.0, h.y + h.h / 2.0, 11.0, mode, th::TEXT);
        ui.textr(r.r() - 6.0, h.y + h.h / 2.0, 10.0, "▾", th::TEXT_DIM);
        anchors[MENU_MODE as usize] = (x, h.b());
        if hov && self.open_menu.is_some() && self.open_menu != Some(MENU_MODE) {
            self.open_menu = Some(MENU_MODE);
        }
        x += mw + 8.0;
        x += self.menu_title(ui, x, h.y, "View", MENU_VIEW, m, anchors);
        if self.sculpt {
            self.menu_title(ui, x, h.y, "Sculpt", MENU_SCULPT, m, anchors);
        } else {
            self.menu_title(ui, x, h.y, "Add", MENU_ADD, m, anchors);
        }
        // viewport shading buttons (right): wireframe, solid, LOD heat
        let cur = if self.wire {
            1
        } else if self.heat {
            2
        } else {
            0
        };
        let order = [1u32, 0, 2];
        let bw = 26.0;
        let mut bx = h.r() - 10.0 - bw * 3.0;
        for v in order {
            let r = Rect::new(bx, h.y + 3.0, bw, h.h - 6.0);
            let on = cur == v;
            let hov = r.contains(m.0, m.1);
            button(ui, r, "", on, hov, Action::SetView(v));
            let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            match v {
                1 => ring(ui, cx, cy, 6.0, th::TEXT),
                0 => disc(ui, cx, cy, 6.0, th::TEXT, 1.0),
                _ => {
                    for (i, c) in [0x2050ffu32, 0x20c060, 0xffd020, 0xff4020]
                        .iter()
                        .enumerate()
                    {
                        ui.fill(cx - 6.0 + i as f32 * 3.0, cy - 6.0, 3.0, 12.0, *c, 1.0);
                    }
                }
            }
            bx += bw;
        }
    }

    fn draw_outliner(&mut self, ui: &mut Ui, l: &Layout, m: (f32, f32)) {
        let o = l.outliner;
        boxed(ui, o, th::EDITOR);
        ui.fill(o.x, o.y, o.w, HEADER_H, th::HEADER, 1.0);
        ui.textc(o.x + 10.0, o.y + HEADER_H / 2.0, 11.0, "Outliner", th::TEXT);
        ui.textr(
            o.r() - 10.0,
            o.y + HEADER_H / 2.0,
            10.0,
            "View Layer",
            th::TEXT_DIM,
        );
        let rows: [(f32, &str, u32); 3] = [
            (0.0, "Scene Collection", th::TEXT_DIM),
            (16.0, "Collection", th::TEXT),
            (32.0, &self.mesh_label, th::TEXT),
        ];
        let mut y = o.y + HEADER_H + 2.0;
        for (i, (ind, name, col)) in rows.iter().enumerate() {
            if y + ROW_H > o.b() {
                break;
            }
            let r = Rect::new(o.x, y, o.w, ROW_H);
            let stripe = if i % 2 == 0 { th::EDITOR } else { 0x282828 };
            let sel = i == 2;
            boxed(ui, r, if sel { th::SELECT_ROW } else { stripe });
            let ix = o.x + 10.0 + ind;
            let cy = y + ROW_H / 2.0;
            match i {
                0 => {
                    ui.fill(ix, cy - 5.0, 10.0, 10.0, th::TEXT_DIM, 1.0);
                    ui.fill(ix + 2.0, cy - 3.0, 6.0, 6.0, th::EDITOR, 1.0);
                }
                1 => {
                    ui.fill(ix, cy - 5.0, 10.0, 10.0, 0xd0d0d0, 1.0);
                    ui.fill(
                        ix + 1.0,
                        cy - 4.0,
                        8.0,
                        8.0,
                        if sel { th::SELECT_ROW } else { stripe },
                        1.0,
                    );
                }
                _ => {
                    ui.line(ix + 5.0, cy - 5.0, ix, cy + 4.0, 1.5, th::OBJECT);
                    ui.line(ix, cy + 4.0, ix + 10.0, cy + 4.0, 1.5, th::OBJECT);
                    ui.line(ix + 10.0, cy + 4.0, ix + 5.0, cy - 5.0, 1.5, th::OBJECT);
                }
            }
            ui.textc(ix + 16.0, cy, 11.0, name, *col);
            if sel {
                // modifier (subdivision) and mesh-data badges, like Blender's object row children icons
                let bx = ix + 22.0 + ui.tw(name, 11.0);
                ui.fill(bx, cy - 4.0, 8.0, 8.0, th::MODIFIER, 1.0);
                ui.line(
                    bx + 12.0 + 4.0,
                    cy - 4.0,
                    bx + 12.0,
                    cy + 4.0,
                    1.5,
                    th::DATA,
                );
                ui.line(bx + 12.0, cy + 4.0, bx + 20.0, cy + 4.0, 1.5, th::DATA);
                ui.line(bx + 20.0, cy + 4.0, bx + 16.0, cy - 4.0, 1.5, th::DATA);
                ui.hot(r.x, r.y, r.w, r.h, Action::SetPropsTab(bl_ui::TAB_OBJECT));
            }
            let _ = m;
            y += ROW_H;
        }
    }

    fn tab_icon(ui: &mut Ui, i: u32, cx: f32, cy: f32) {
        match i {
            bl_ui::TAB_TOOL => {
                ui.line(cx - 5.0, cy + 5.0, cx + 4.0, cy - 4.0, 2.0, 0xc8c8c8);
                disc(ui, cx - 5.0, cy + 5.0, 2.5, 0xc8c8c8, 1.0);
            }
            bl_ui::TAB_RENDER => {
                ui.fill(cx - 6.0, cy - 4.0, 12.0, 9.0, 0xb0b0b0, 1.0);
                ui.fill(cx - 2.0, cy - 6.0, 4.0, 2.0, 0xb0b0b0, 1.0);
                disc(ui, cx, cy + 0.5, 2.5, 0x2b2b2b, 1.0);
            }
            bl_ui::TAB_OUTPUT => {
                ui.fill(cx - 6.0, cy - 2.0, 12.0, 7.0, 0xb0b0b0, 1.0);
                ui.fill(cx - 4.0, cy - 6.0, 8.0, 4.0, 0xe0e0e0, 1.0);
                ui.fill(cx - 3.0, cy + 1.0, 6.0, 5.0, 0xe0e0e0, 1.0);
            }
            bl_ui::TAB_OBJECT => {
                ui.fill(cx - 5.0, cy - 5.0, 10.0, 10.0, th::OBJECT, 1.0);
                ui.fill(cx - 3.0, cy - 3.0, 6.0, 6.0, 0x8a5520, 1.0);
            }
            bl_ui::TAB_MODIFIERS => {
                ui.line(cx - 5.0, cy + 5.0, cx + 3.0, cy - 3.0, 2.5, th::MODIFIER);
                ring(ui, cx + 3.5, cy - 3.5, 3.0, th::MODIFIER);
            }
            _ => {
                ui.line(cx, cy - 6.0, cx - 6.0, cy + 5.0, 1.5, th::DATA);
                ui.line(cx - 6.0, cy + 5.0, cx + 6.0, cy + 5.0, 1.5, th::DATA);
                ui.line(cx + 6.0, cy + 5.0, cx, cy - 6.0, 1.5, th::DATA);
            }
        }
    }

    fn draw_props(&mut self, ui: &mut Ui, l: &Layout, f: &FrameStats, m: (f32, f32)) {
        let (tabs, body) = (l.props_tabs, l.props_body);
        boxed(ui, tabs, 0x232323);
        for i in 0..bl_ui::PROP_TABS.len() as u32 {
            let r = Rect::new(
                tabs.x + 2.0,
                tabs.y + 6.0 + i as f32 * 30.0,
                tabs.w - 4.0,
                26.0,
            );
            if r.b() > tabs.b() {
                break;
            }
            let on = self.props_tab == i;
            if on || r.contains(m.0, m.1) {
                boxed(ui, r, if on { th::PANEL } else { th::HEADER });
            }
            Self::tab_icon(ui, i, r.x + r.w / 2.0, r.y + r.h / 2.0);
            ui.hot(r.x, r.y, r.w, r.h, Action::SetPropsTab(i));
        }
        boxed(ui, body, th::EDITOR);
        let mut p = Pane {
            x: body.x,
            w: body.w,
            y: body.y + HEADER_H + 2.0 - self.props_scroll,
            top: body.y + HEADER_H,
            bottom: body.b(),
        };
        let start = p.y;
        match self.props_tab {
            bl_ui::TAB_TOOL => self.props_tool(ui, &mut p, m),
            bl_ui::TAB_RENDER => self.props_render(ui, &mut p, f, m),
            bl_ui::TAB_OUTPUT => self.props_output(ui, &mut p, f, m),
            bl_ui::TAB_OBJECT => self.props_object(ui, &mut p, m),
            bl_ui::TAB_MODIFIERS => self.props_modifiers(ui, &mut p, m),
            _ => self.props_data(ui, &mut p, f),
        }
        // clamp scrolling to content height
        let content = p.y - start + 8.0;
        let room = body.h - HEADER_H;
        self.props_scroll = self.props_scroll.min((content - room).max(0.0));
        // header drawn last so scrolled rows never cover it
        ui.fill(body.x, body.y, body.w, HEADER_H, th::HEADER, 1.0);
        let crumb = match self.props_tab {
            bl_ui::TAB_OBJECT | bl_ui::TAB_MODIFIERS | bl_ui::TAB_DATA => format!(
                "{}  ▸  {}",
                self.mesh_label,
                bl_ui::PROP_TABS[self.props_tab as usize]
            ),
            t => format!("Scene  ▸  {}", bl_ui::PROP_TABS[t as usize]),
        };
        ui.textc(
            body.x + 10.0,
            body.y + HEADER_H / 2.0,
            11.0,
            &crumb,
            th::TEXT,
        );
    }

    fn props_tool(&mut self, ui: &mut Ui, p: &mut Pane, m: (f32, f32)) {
        if self.panel(ui, p, 10, "Brushes") {
            let row1: Vec<(&str, bool, Action)> = bl_ui::TOOLS[..2]
                .iter()
                .map(|(n, id)| (*n, self.brush_mode == *id, Action::SetBrush(*id)))
                .collect();
            let row2: Vec<(&str, bool, Action)> = bl_ui::TOOLS[2..]
                .iter()
                .map(|(n, id)| (*n, self.brush_mode == *id, Action::SetBrush(*id)))
                .collect();
            self.buttons_row(ui, p, &row1, m);
            self.buttons_row(ui, p, &row2, m);
        }
        if self.panel(ui, p, 11, "Brush Settings") {
            self.field(
                ui,
                p,
                "Radius",
                &format!("{:.3}", self.brush_scr),
                Param::Radius,
                true,
                m,
            );
            self.field(
                ui,
                p,
                "Strength",
                &format!("{:.3}", self.strength),
                Param::Strength,
                true,
                m,
            );
            self.field(
                ui,
                p,
                "Falloff",
                &format!("{:.2}", self.falloff),
                Param::Falloff,
                true,
                m,
            );
            self.info(ui, p, "Invert", "hold Ctrl");
        }
        if self.panel(ui, p, 12, "Stroke") {
            self.check(
                ui,
                p,
                "Alpha Rotation",
                self.alpha_rot,
                Action::ToggleAlphaRot,
            );
            self.check(
                ui,
                p,
                "Alpha Follows Stroke",
                self.follow,
                Action::ToggleFollow,
            );
        }
        if self.panel(ui, p, 13, "Texture") {
            let side = ((p.w - 24.0 - 12.0) / 4.0).min(48.0);
            let h = side + 8.0;
            if p.vis(h) {
                Self::row_bg(ui, p, h);
                for i in 0..4usize {
                    ui.swatch(
                        i,
                        p.x + 12.0 + i as f32 * (side + 4.0),
                        p.y + 4.0,
                        side,
                        i == 0,
                        th::ACTIVE,
                    );
                }
            }
            p.y += h;
            let name = self.alpha_name.clone();
            self.info(ui, p, "Alpha", &name);
            self.info(ui, p, "Load", "drop a PNG / JPG");
        }
        if self.panel(ui, p, 14, "Options") {
            self.check(ui, p, "Deform Base Cage", self.deform, Action::ToggleDeform);
        }
    }

    fn props_render(&mut self, ui: &mut Ui, p: &mut Pane, f: &FrameStats, m: (f32, f32)) {
        p.y += 4.0;
        self.info(ui, p, "Render Engine", "infinimesh");
        if self.panel(ui, p, 20, "Level of Detail") {
            self.check(ui, p, "Adaptive LOD", self.lod, Action::ToggleLod);
            self.field(
                ui,
                p,
                "Target Edge",
                &format!("{:.1} px", self.target_px),
                Param::LodTarget,
                true,
                m,
            );
            self.info(
                ui,
                p,
                "Effective (controller)",
                &format!("{:.1} px", self.target_px * self.lod_scale),
            );
            self.check(ui, p, "LOD Heat Map", self.heat, Action::ToggleHeat);
        }
        if self.panel(ui, p, 21, "Culling") {
            self.check(
                ui,
                p,
                "Occlusion (Hi-Z)",
                self.occlusion,
                Action::ToggleOcclusion,
            );
            self.check(
                ui,
                p,
                "Two-Phase Occlusion",
                self.phase2,
                Action::TogglePhase2,
            );
            self.check(
                ui,
                p,
                "Node Work Queue",
                self.cull_queue,
                Action::ToggleCullQueue,
            );
            self.check(
                ui,
                p,
                "Hardware Backface Cull",
                self.hw_cull,
                Action::ToggleCull,
            );
        }
        if self.panel(ui, p, 22, "Performance") {
            self.check(ui, p, "VSync", self.vsync, Action::ToggleVsync);
            self.check(ui, p, "Procedural Noise", self.noise, Action::ToggleNoise);
            self.check(
                ui,
                p,
                "Budget Controller v2",
                self.ctrl_v2,
                Action::ToggleCtrlV2,
            );
            self.check(
                ui,
                p,
                "SAGE Caps",
                self.sage_caps_on,
                Action::ToggleSageCaps,
            );
            self.check(
                ui,
                p,
                "Patch Blend 0.25",
                self.blend_low,
                Action::ToggleBlend025,
            );
            let lab = format!("SAGE Mode {}", self.sage_mode.key());
            self.buttons_row(ui, p, &[(lab.as_str(), false, Action::CycleSageMode)], m);
        }
        if self.panel(ui, p, 23, "Culling Statistics") {
            let st = self.stats;
            let pc = self.mesh.patch_count;
            let total = pc.max(1) as f32;
            let mut rows: Vec<(&str, u64, u32)> = vec![
                ("Patches total", pc as u64, 0x707070),
                ("Frustum", st[STAT_BASE] as u64, 0x707070),
                ("Normal cone", st[STAT_BASE + 1] as u64, 0x707070),
                ("Occlusion · drawn", st[STAT_BASE + 2] as u64, th::ACTIVE),
                ("Dropped (list full)", st[STAT_BASE + 3] as u64, 0xd9534f),
                ("Stack/queue full", st[STAT_BASE + 4] as u64, 0xd9534f),
                ("Guard / rounds left", st[STAT_BASE + 5] as u64, 0xd9534f),
            ];
            if self.phase2 {
                rows.push((
                    "Phase 2 · Hi-Z rejected",
                    self.phase2_stats[1] as u64,
                    0x707070,
                ));
                rows.push((
                    "Phase 2 · recovered",
                    self.phase2_stats[0] as u64,
                    th::ACTIVE,
                ));
            }
            for (l, n, c) in rows {
                self.bar(ui, p, l, n, n as f32 / total, c);
            }
        }
        if self.panel(ui, p, 24, "Patches per Level") {
            let maxn = f.lvl_cnt.iter().copied().max().unwrap_or(1).max(2) as f32;
            for lv in 0..NL {
                if f.lvl_cnt[lv] > 0 || lv < 4 {
                    let n = f.lvl_cnt[lv] as f32;
                    let fr = if n > 0.0 {
                        (n.log10() / maxn.log10()).clamp(0.02, 1.0)
                    } else {
                        0.0
                    };
                    self.bar(
                        ui,
                        p,
                        &format!("L{} (log)", lv),
                        f.lvl_cnt[lv] as u64,
                        fr,
                        th::ACTIVE,
                    );
                }
            }
        }
    }

    fn props_output(&mut self, ui: &mut Ui, p: &mut Pane, f: &FrameStats, m: (f32, f32)) {
        if self.panel(ui, p, 30, "Export glTF (.glb)") {
            self.buttons_row(
                ui,
                p,
                &[
                    ("1M", false, Action::Export1M),
                    ("10M", false, Action::Export10M),
                    ("100M", false, Action::Export100M),
                ],
                m,
            );
        }
        if self.panel(ui, p, 31, "Export FBX") {
            self.buttons_row(
                ui,
                p,
                &[
                    ("1M", false, Action::ExportFbx1M),
                    ("10M", false, Action::ExportFbx10M),
                    ("100M", false, Action::ExportFbx100M),
                ],
                m,
            );
        }
        if self.panel(ui, p, 32, "Sculpt File") {
            self.buttons_row(
                ui,
                p,
                &[
                    ("Save .mpz", false, Action::SaveMpz),
                    ("Load .mpz", false, Action::LoadMpz),
                ],
                m,
            );
            self.buttons_row(
                ui,
                p,
                &[
                    ("Save Session", false, Action::SaveSession),
                    ("Load Session", false, Action::LoadSession),
                ],
                m,
            );
        }
        if self.panel(ui, p, 33, "Memory") {
            self.info(ui, p, "GPU memory used", &format!("{:.1} MB", f.mem_mb));
            self.info(
                ui,
                p,
                "Explicit mesh would be",
                &format!("{} GB", human_words(f.explicit_gb)),
            );
            self.info(
                ui,
                p,
                "Sculpt tiles",
                &format!("{} / {}", self.next_tile, self.mesh.max_tiles),
            );
        }
    }

    fn props_object(&mut self, ui: &mut Ui, p: &mut Pane, m: (f32, f32)) {
        p.y += 4.0;
        let name = self.mesh_label.clone();
        self.info(ui, p, "Object", &name);
        if self.panel(ui, p, 40, "Viewport Display") {
            let cur = if self.wire {
                1
            } else if self.heat {
                2
            } else {
                0
            };
            self.buttons_row(
                ui,
                p,
                &[
                    ("Solid", cur == 0, Action::SetView(0)),
                    ("Wire", cur == 1, Action::SetView(1)),
                    ("LOD Heat", cur == 2, Action::SetView(2)),
                ],
                m,
            );
        }
        if self.panel(ui, p, 41, "Mode") {
            let mi = bl_ui::mode_index(self.sculpt, self.deform);
            let items: Vec<(&str, bool, Action)> = bl_ui::MODES
                .iter()
                .enumerate()
                .map(|(i, n)| (*n, mi == i as u32, Action::SetMode(i as u32)))
                .collect();
            self.buttons_row(ui, p, &items, m);
        }
    }

    fn props_modifiers(&mut self, ui: &mut Ui, p: &mut Pane, m: (f32, f32)) {
        if self.panel(ui, p, 50, "Subdivision") {
            self.field(
                ui,
                p,
                "Levels Viewport",
                &self.lmax.to_string(),
                Param::MaxLevel,
                false,
                m,
            );
            self.buttons_row(
                ui,
                p,
                &[
                    ("Subdivide +", false, Action::SubdivUp),
                    ("Subdivide −", false, Action::SubdivDown),
                ],
                m,
            );
            self.check(
                ui,
                p,
                "Auto (zoom raises level)",
                self.auto_subdiv,
                Action::ToggleAuto,
            );
            self.check(
                ui,
                p,
                "Patch Blend 0.25",
                self.blend_low,
                Action::ToggleBlend025,
            );
            self.info(ui, p, "Max level", &MAX_LEVEL.to_string());
        }
    }

    fn props_data(&mut self, ui: &mut Ui, p: &mut Pane, f: &FrameStats) {
        if self.panel(ui, p, 60, "Mesh") {
            let name = self.mesh_label.clone();
            let d = self.mesh.disp_res;
            self.info(ui, p, "Base", &name);
            self.info(ui, p, "Patches", &commas(self.mesh.patch_count as u64));
            self.info(ui, p, "Displacement grid", &format!("{} × {}", d, d));
            self.info(
                ui,
                p,
                "Grid per patch",
                &format!("{} × {}", human_words(f.grid_pp), human_words(f.grid_pp)),
            );
            self.info(ui, p, "Quads per patch", &human_words(f.per_patch));
            self.info(ui, p, "Model quads", &human_words(f.model_quads));
        }
    }

    fn draw_timeline(&mut self, ui: &mut Ui, l: &Layout, m: (f32, f32)) {
        let t = l.timeline;
        boxed(ui, t, th::EDITOR);
        let hh = HEADER_H.min(t.h);
        ui.fill(t.x, t.y, t.w, hh, th::HEADER, 1.0);
        ui.textc(t.x + 10.0, t.y + hh / 2.0, 11.0, "Timeline", th::TEXT);
        // transport controls, centred
        let bw = 26.0;
        let cx = t.x + t.w / 2.0;
        let by = t.y + 3.0;
        let playing = self.play.is_some();
        let ctrls = [
            ("|◂", Action::JumpFrame(bl_ui::FRAME_START), false),
            (
                if playing { "||" } else { "▸" },
                Action::TogglePlay,
                playing,
            ),
            ("▸|", Action::JumpFrame(bl_ui::FRAME_END), false),
        ];
        let mut x = cx - bw * 1.5 - 60.0;
        for (lab, a, on) in ctrls {
            let r = Rect::new(x, by, bw, hh - 6.0);
            button(ui, r, lab, on, r.contains(m.0, m.1), a);
            x += bw + 1.0;
        }
        // current frame field
        let fr = Rect::new(x + 8.0, by, 64.0, hh - 6.0);
        let fh = fr.contains(m.0, m.1) || self.drag.map(|d| d.0) == Some(Param::Frame);
        button(
            ui,
            fr,
            &self.frame.to_string(),
            false,
            fh,
            Action::Drag(Param::Frame),
        );
        ui.hot(fr.x, fr.y, 12.0, fr.h, Action::Nudge(Param::Frame, -1));
        ui.hot(
            fr.r() - 12.0,
            fr.y,
            12.0,
            fr.h,
            Action::Nudge(Param::Frame, 1),
        );
        let se = format!("Start {}   End {}", bl_ui::FRAME_START, bl_ui::FRAME_END);
        ui.textc(fr.r() + 14.0, t.y + hh / 2.0, 11.0, &se, th::TEXT_DIM);
        // ruler
        let rx0 = t.x + 16.0;
        let rw = (t.w - 32.0).max(1.0);
        let ry = t.y + hh;
        let rh = t.h - hh;
        if rh < 8.0 {
            return;
        }
        self.ruler = (rx0, rw);
        let step = if rw > 900.0 {
            10
        } else if rw > 400.0 {
            25
        } else {
            50
        };
        let mut fnum = 0;
        while fnum <= bl_ui::FRAME_END {
            if fnum >= bl_ui::FRAME_START || fnum == 0 {
                let fx = bl_ui::frame_x(fnum.max(bl_ui::FRAME_START), rx0, rw);
                ui.fill(fx, ry + 18.0, 1.0, rh - 18.0, 0x222222, 1.0);
                let s = fnum.max(bl_ui::FRAME_START).to_string();
                let tw = ui.tw(&s, 10.0);
                ui.textc(fx - tw / 2.0, ry + 9.0, 10.0, &s, th::TEXT_DIM);
            }
            fnum += step;
        }
        let px = bl_ui::frame_x(self.frame, rx0, rw);
        ui.fill(px - 1.0, ry + 2.0, 2.0, rh - 2.0, th::PLAYHEAD, 1.0);
        let s = self.frame.to_string();
        let tw = ui.tw(&s, 10.0) + 10.0;
        ui.fill(px - tw / 2.0, ry + 2.0, tw, 15.0, th::PLAYHEAD, 1.0);
        ui.textc(px - tw / 2.0 + 5.0, ry + 9.5, 10.0, &s, th::TEXT_HI);
        ui.hot(t.x, ry, t.w, rh, Action::Scrub);
    }

    fn draw_status(&mut self, ui: &mut Ui, l: &Layout, f: &FrameStats) {
        let s = l.status;
        boxed(ui, s, th::HEADER);
        let cy = s.y + s.h / 2.0;
        let hints: &[(&str, &str)] = if self.sculpt {
            &[
                ("LMB", "Sculpt"),
                ("Ctrl", "Invert"),
                ("RMB", "Rotate View"),
                ("MMB", "Rotate View"),
                ("Shift MMB", "Pan View"),
                ("Wheel", "Zoom"),
            ]
        } else {
            &[
                ("MMB", "Rotate View"),
                ("Shift MMB", "Pan View"),
                ("Wheel", "Zoom"),
                ("Numpad 1/3/7", "Axis Views"),
                ("Space", "Play"),
            ]
        };
        let mut x = s.x + 10.0;
        for (k, d) in hints {
            let kw = ui.tw(k, 10.0) + 8.0;
            ui.fill(x, cy - 7.0, kw, 14.0, th::WIDGET, 1.0);
            ui.textc(x + 4.0, cy, 10.0, k, th::TEXT);
            x += kw + 5.0;
            ui.textc(x, cy, 10.0, d, th::TEXT_DIM);
            x += ui.tw(d, 10.0) + 16.0;
        }
        let right = format!(
            "Collection | {}  |  Patches {}  |  Quads {}  |  {:.0} fps  |  infinimesh {}",
            self.mesh_label,
            commas(self.mesh.patch_count as u64),
            human_words(f.drawn_quads),
            f.fps,
            env!("CARGO_PKG_VERSION")
        );
        if s.r() - 10.0 - ui.tw(&right, 10.0) > x {
            ui.textr(s.r() - 10.0, cy, 10.0, &right, th::TEXT_DIM);
        }
    }

    fn draw_menu(&mut self, ui: &mut Ui, l: &Layout, id: u32, anchor: (f32, f32), m: (f32, f32)) {
        let items = menu_items(id);
        // click anywhere else closes the menu (added first so the items win the hit test)
        ui.hot(0.0, 0.0, l.topbar.w, l.status.b(), Action::CloseMenu);
        let mut w: f32 = 170.0;
        for itm in &items {
            w = w.max(ui.tw(itm.label, 11.0) + ui.tw(itm.key, 10.0) + 56.0);
        }
        let h: f32 = items
            .iter()
            .map(|i| if i.action.is_some() { ROW_H } else { 7.0 })
            .sum::<f32>()
            + 8.0;
        let x = anchor.0.min(l.topbar.w - w - 2.0).max(0.0);
        let y = anchor.1;
        ui.fill(x + 3.0, y + 3.0, w, h, 0x000000, 0.35);
        ui.fill(x, y, w, h, 0x3a3a3a, 1.0);
        ui.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 0x181818, 0.98);
        ui.hot(x, y, w, h, Action::Noop);
        let mut iy = y + 4.0;
        for itm in &items {
            match itm.action {
                None => {
                    ui.fill(x + 8.0, iy + 3.0, w - 16.0, 1.0, 0x3a3a3a, 1.0);
                    iy += 7.0;
                }
                Some(a) => {
                    let r = Rect::new(x + 3.0, iy, w - 6.0, ROW_H);
                    if r.contains(m.0, m.1) {
                        boxed(ui, r, th::ACTIVE);
                    }
                    ui.textc(x + 14.0, iy + ROW_H / 2.0, 11.0, itm.label, th::TEXT);
                    if !itm.key.is_empty() {
                        ui.textr(x + w - 12.0, iy + ROW_H / 2.0, 10.0, itm.key, th::TEXT_DIM);
                    }
                    ui.hot(r.x, r.y, r.w, r.h, a);
                    iy += ROW_H;
                }
            }
        }
    }
}

fn drag_value_for(s: &State, p: Param, dx: f32, acc: &mut f32) -> f32 {
    bl_ui::drag_value(p, s.param_get(p), dx, acc, MAX_LEVEL as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_are_well_formed() {
        for id in 0..MENU_COUNT as u32 {
            let items = menu_items(id);
            assert!(!items.is_empty(), "menu {id} empty");
            assert!(
                items.first().unwrap().action.is_some() && items.last().unwrap().action.is_some(),
                "menu {id} starts/ends with separator"
            );
            for w in items.windows(2) {
                assert!(
                    w[0].action.is_some() || w[1].action.is_some(),
                    "menu {id} double separator"
                );
            }
            for itm in &items {
                if let Some(a) = itm.action {
                    assert!(
                        !matches!(a, Action::OpenMenu(_) | Action::CloseMenu | Action::Noop),
                        "menu {id} item {} would not act",
                        itm.label
                    );
                    assert!(!itm.label.is_empty());
                }
            }
        }
        assert!(menu_items(99).is_empty());
    }

    #[test]
    fn view_menu_covers_all_six_axis_views() {
        let views: Vec<u32> = menu_items(MENU_VIEW)
            .iter()
            .filter_map(|i| match i.action {
                Some(Action::SnapView(v)) => Some(v),
                _ => None,
            })
            .collect();
        let mut sorted = views.clone();
        sorted.sort();
        assert_eq!(sorted, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn mode_menu_matches_mode_names() {
        let items = menu_items(MENU_MODE);
        assert_eq!(items.len(), bl_ui::MODES.len());
        for (i, itm) in items.iter().enumerate() {
            assert_eq!(itm.label, bl_ui::MODES[i]);
            assert!(itm.action == Some(Action::SetMode(i as u32)));
        }
    }
}
