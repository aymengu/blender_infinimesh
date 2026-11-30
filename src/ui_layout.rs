//! Window area layout after the `Blender 6.0 UI.html` screen: top bar (menus + workspace tabs),
//! sub bar (General / View / Custom), main row (outliner | viewport | properties), timeline, status bar.
//! Pure geometry in logical UI pixels; the drawing helper at the bottom only paints chrome.
use crate::{theme, Ui};

pub(crate) const TOPBAR_H: f32 = 28.0;
pub(crate) const SUBBAR_H: f32 = 16.0;
pub(crate) const STATUS_H: f32 = 20.0;
pub(crate) const TIMELINE_H: f32 = 222.0;
pub(crate) const MIN_VIEW_H: f32 = 100.0;
pub(crate) const WORKSPACES: [&str; 11] = [
    "Layout", "Modeling", "Sculpting", "UV Editing", "Texture Paint", "Shading", "Animation", "Rendering", "Compositing",
    "Geometry Nodes", "Scripting",
];
pub(crate) const SUB_TABS: [&str; 3] = ["General", "View", "Custom"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
}

impl Rect {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }
    pub(crate) fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub(crate) fn right(&self) -> f32 {
        self.x + self.w
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Areas {
    pub(crate) topbar: Rect,
    pub(crate) subbar: Rect,
    pub(crate) outliner: Rect,
    pub(crate) viewport: Rect,
    pub(crate) properties: Rect,
    pub(crate) timeline: Rect,
    pub(crate) status: Rect,
}

/// Tile the window: `left_w` outliner, `right_w` properties, the viewport takes the rest.
pub(crate) fn compute(ui_w: f32, ui_h: f32, left_w: f32, right_w: f32) -> Areas {
    let top = TOPBAR_H + SUBBAR_H;
    let vw = (ui_w - left_w - right_w).max(64.0);
    let vh = (ui_h - top - STATUS_H - TIMELINE_H).max(MIN_VIEW_H);
    Areas {
        topbar: Rect::new(0.0, 0.0, ui_w, TOPBAR_H),
        subbar: Rect::new(0.0, TOPBAR_H, ui_w, SUBBAR_H),
        outliner: Rect::new(0.0, top, left_w, vh),
        viewport: Rect::new(left_w, top, vw, vh),
        properties: Rect::new(left_w + vw, top, right_w, vh),
        timeline: Rect::new(0.0, top + vh, ui_w, TIMELINE_H),
        status: Rect::new(0.0, top + vh + TIMELINE_H, ui_w, STATUS_H),
    }
}

/// Left edge of each tab of a row, given text widths: `pad` each side, `gap` between tabs.
pub(crate) fn tab_spans(x0: f32, widths: &[f32], pad: f32, gap: f32) -> Vec<(f32, f32)> {
    let mut x = x0;
    widths
        .iter()
        .map(|w| {
            let s = (x, w + 2.0 * pad);
            x += s.0 - x + s.1 + gap;
            s
        })
        .collect()
}

/// Workspace tabs in the top bar (from `x0`) and the sub bar tabs. `ws` / `sub` = active tab index.
pub(crate) fn draw(ui: &mut Ui, a: &Areas, x0: f32, ws: usize, sub: usize) {
    let fs = 10.0;
    ui.fill(a.subbar.x, a.subbar.y, a.subbar.w, a.subbar.h, theme::HEADER_BG, 1.0);
    let w: Vec<f32> = WORKSPACES.iter().map(|t| ui.tw(t, fs)).collect();
    for (i, (x, tw)) in tab_spans(x0, &w, 12.0, 2.0).into_iter().enumerate() {
        if i == ws {
            ui.fill(x, 6.0, tw, a.topbar.h - 6.0, theme::WIDGET_OUTLINE, 1.0);
        }
        ui.textc(x + 12.0, a.topbar.h / 2.0 + 2.0, fs, WORKSPACES[i], if i == ws { theme::TEXT_SEL } else { theme::TEXT });
    }
    let w: Vec<f32> = SUB_TABS.iter().map(|t| ui.tw(t, fs)).collect();
    for (i, (x, tw)) in tab_spans(40.0, &w, 12.0, 2.0).into_iter().enumerate() {
        if i == sub {
            ui.fill(x, a.subbar.y + 1.0, tw, a.subbar.h - 1.0, theme::WIDGET_OUTLINE, 1.0);
        }
        ui.textc(x + 12.0, a.subbar.y + a.subbar.h / 2.0, fs, SUB_TABS[i], if i == sub { theme::TEXT_SEL } else { theme::TEXT_DIM });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_tile_the_window_without_overlap() {
        let a = compute(1883.0, 918.0, 220.0, 425.0);
        assert_eq!(a.outliner.right(), a.viewport.x);
        assert_eq!(a.viewport.right(), a.properties.x);
        assert_eq!(a.properties.right(), 1883.0);
        assert_eq!(a.viewport.bottom(), a.timeline.y);
        assert_eq!(a.timeline.bottom(), a.status.y);
        assert_eq!(a.status.bottom(), 918.0);
        assert_eq!(a.subbar.y, a.topbar.bottom());
        assert_eq!(a.viewport.y, a.subbar.bottom());
    }

    #[test]
    fn matches_reference_bars_and_timeline() {
        let a = compute(1883.0, 918.0, 220.0, 425.0);
        assert!((a.viewport.y - 44.0).abs() < 1.0);
        assert_eq!(a.viewport.h, 918.0 - 44.0 - 20.0 - 222.0);
        assert_eq!(a.timeline.h, 222.0);
        assert_eq!(a.status.h, 20.0);
    }

    #[test]
    fn tiny_window_keeps_min_viewport() {
        let a = compute(300.0, 200.0, 220.0, 425.0);
        assert!(a.viewport.h >= MIN_VIEW_H && a.viewport.w >= 64.0);
    }

    #[test]
    fn tab_spans_advance_by_width_pad_gap() {
        let s = tab_spans(10.0, &[20.0, 30.0], 5.0, 2.0);
        assert_eq!(s, vec![(10.0, 30.0), (42.0, 40.0)]);
    }
}
