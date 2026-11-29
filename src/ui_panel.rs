//! Pure collapsible-panel state: header click toggles, Ctrl+click collapses all others,
//! header hit test and stacked layout (collapsed panels only take their header height).

pub(crate) const HEADER_H: f32 = 22.0;
pub(crate) const PANEL_GAP: f32 = 2.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Panels {
    pub(crate) open: Vec<bool>,
}

impl Panels {
    pub(crate) fn new(count: usize) -> Self {
        Panels { open: vec![true; count] }
    }

    /// Header click on panel `i`. Plain click toggles it; Ctrl+click opens it and
    /// collapses every other panel (a second Ctrl+click on the sole open one reopens all).
    pub(crate) fn click(&mut self, i: usize, ctrl: bool) {
        if i >= self.open.len() {
            return;
        }
        if !ctrl {
            self.open[i] = !self.open[i];
            return;
        }
        let only_this = self.open[i] && self.open.iter().enumerate().all(|(k, &o)| k == i || !o);
        if only_this {
            self.open.iter_mut().for_each(|o| *o = true);
        } else {
            for (k, o) in self.open.iter_mut().enumerate() {
                *o = k == i;
            }
        }
    }

    /// Top-left y of each panel and total height, for panels with content heights `content_h`.
    pub(crate) fn layout(&self, y: f32, content_h: &[f32]) -> (Vec<f32>, f32) {
        let mut ys = Vec::with_capacity(self.open.len());
        let mut cur = y;
        for (i, &o) in self.open.iter().enumerate() {
            ys.push(cur);
            cur += HEADER_H + if o { content_h.get(i).copied().unwrap_or(0.0).max(0.0) } else { 0.0 } + PANEL_GAP;
        }
        (ys, cur - y)
    }

    /// Index of the panel whose header contains `p`, given the panel tops from `layout`.
    pub(crate) fn header_at(&self, x: f32, w: f32, ys: &[f32], p: (f32, f32)) -> Option<usize> {
        if p.0 < x || p.0 >= x + w {
            return None;
        }
        ys.iter().position(|&y| p.1 >= y && p.1 < y + HEADER_H)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_toggles() {
        let mut p = Panels::new(3);
        p.click(1, false);
        assert_eq!(p.open, vec![true, false, true]);
        p.click(1, false);
        assert_eq!(p.open, vec![true, true, true]);
    }

    #[test]
    fn ctrl_click_collapses_others_then_reopens_all() {
        let mut p = Panels::new(3);
        p.click(2, true);
        assert_eq!(p.open, vec![false, false, true]);
        p.click(2, true);
        assert_eq!(p.open, vec![true, true, true]);
    }

    #[test]
    fn out_of_range_click_is_ignored() {
        let mut p = Panels::new(2);
        p.click(5, true);
        assert_eq!(p.open, vec![true, true]);
    }

    #[test]
    fn collapsed_panel_takes_only_header_height() {
        let mut p = Panels::new(2);
        let (_, open_total) = p.layout(0.0, &[100.0, 50.0]);
        p.click(0, false);
        let (ys, total) = p.layout(10.0, &[100.0, 50.0]);
        assert_eq!(open_total - total, 100.0);
        assert_eq!(ys[0], 10.0);
        assert_eq!(ys[1], 10.0 + HEADER_H + PANEL_GAP);
    }

    #[test]
    fn header_hit_test() {
        let p = Panels::new(2);
        let (ys, _) = p.layout(0.0, &[30.0, 30.0]);
        assert_eq!(p.header_at(5.0, 100.0, &ys, (50.0, 10.0)), Some(0));
        assert_eq!(p.header_at(5.0, 100.0, &ys, (50.0, 30.0)), None);
        assert_eq!(p.header_at(5.0, 100.0, &ys, (50.0, ys[1] + 1.0)), Some(1));
        assert_eq!(p.header_at(5.0, 100.0, &ys, (4.0, 10.0)), None);
    }
}
