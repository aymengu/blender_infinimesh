//! Dropdown geometry and item hit testing (pure logic; text widths are passed in).
use crate::ui_menu_items::Item;

// Values from the spec's #mn rules: row = 5px pad + 12px text + 5px pad, box = 1px border + 4px pad,
// item side pad 12px, min-width 176px, gap 18px between label and shortcut.
pub(crate) const ROW_H: f32 = 25.0;
pub(crate) const PAD_Y: f32 = 5.0;
pub(crate) const SEP_H: f32 = 7.0;
pub(crate) const PAD_X: f32 = 17.0;
pub(crate) const MIN_W: f32 = 176.0;
pub(crate) const SHORTCUT_GAP: f32 = 18.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Dropdown {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Top y and height of each item row, aligned with the items slice.
    pub rows: Vec<(f32, f32)>,
}

/// Dropdown under a title at (`anchor_x`, `bar_bottom`). `widths[i]` = (label width, shortcut width) of item `i`
/// (ignored for separators). The box is clamped to stay inside a `win` = (w, h) window.
pub(crate) fn layout(items: &[Item], widths: &[(f32, f32)], anchor_x: f32, bar_bottom: f32, win: (f32, f32)) -> Dropdown {
    let mut inner = 0.0f32;
    let mut rows = Vec::with_capacity(items.len());
    let mut cur = bar_bottom + PAD_Y;
    for (i, it) in items.iter().enumerate() {
        match it {
            Item::Separator => {
                rows.push((cur, SEP_H));
                cur += SEP_H;
            }
            Item::Entry { .. } => {
                let (lw, sw) = widths.get(i).copied().unwrap_or((0.0, 0.0));
                let gap = if sw > 0.0 { SHORTCUT_GAP } else { 0.0 };
                inner = inner.max(lw + gap + sw);
                rows.push((cur, ROW_H));
                cur += ROW_H;
            }
        }
    }
    let w = (inner + 2.0 * PAD_X).max(MIN_W);
    let h = if rows.is_empty() { 0.0 } else { cur + PAD_Y - bar_bottom };
    let x = anchor_x.min(win.0 - w).max(0.0);
    let y = bar_bottom.min(win.1 - h).max(0.0);
    let dy = y - bar_bottom;
    for r in rows.iter_mut() {
        r.0 += dy;
    }
    Dropdown { x, y, w, h, rows }
}

/// Index of the entry under `p`; `None` outside the box or on a separator.
pub(crate) fn item_at(d: &Dropdown, items: &[Item], p: (f32, f32)) -> Option<usize> {
    if p.0 < d.x || p.0 >= d.x + d.w || p.1 < d.y || p.1 >= d.y + d.h {
        return None;
    }
    d.rows
        .iter()
        .position(|&(y, h)| p.1 >= y && p.1 < y + h)
        .filter(|&i| matches!(items.get(i), Some(Item::Entry { .. })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_menu_items::{items, ItemId};

    fn sample() -> ([Item; 3], Vec<(f32, f32)>) {
        let its = [
            Item::Entry { id: ItemId::Undo, label: "Undo", shortcut: "Ctrl+Z" },
            Item::Separator,
            Item::Entry { id: ItemId::ResetSculpt, label: "Reset", shortcut: "" },
        ];
        (its, vec![(40.0, 50.0), (0.0, 0.0), (60.0, 0.0)])
    }

    #[test]
    fn hit_test_rows() {
        let (its, w) = sample();
        let d = layout(&its, &w, 10.0, 32.0, (800.0, 600.0));
        assert_eq!(item_at(&d, &its, (20.0, 40.0)), Some(0));
        assert_eq!(item_at(&d, &its, (20.0, 32.0 + PAD_Y + ROW_H + SEP_H + 3.0)), Some(2));
    }

    #[test]
    fn separator_skipped_and_outside_none() {
        let (its, w) = sample();
        let d = layout(&its, &w, 10.0, 32.0, (800.0, 600.0));
        assert_eq!(item_at(&d, &its, (20.0, 32.0 + PAD_Y + ROW_H + 2.0)), None);
        assert_eq!(item_at(&d, &its, (5.0, 40.0)), None);
        assert_eq!(item_at(&d, &its, (20.0, 10.0)), None);
        assert_eq!(item_at(&d, &its, (20.0, 32.0 + d.h)), None);
    }

    #[test]
    fn width_grows_with_content_and_clamps_right_edge() {
        let (its, _) = sample();
        let w = vec![(100.0, 60.0), (0.0, 0.0), (60.0, 0.0)];
        let d = layout(&its, &w, 790.0, 32.0, (800.0, 600.0));
        assert!((d.w - (100.0 + SHORTCUT_GAP + 60.0 + 2.0 * PAD_X).max(MIN_W)).abs() < 1e-4);
        assert!((d.x + d.w - 800.0).abs() < 1e-4);
    }

    #[test]
    fn min_width_and_bottom_clamp() {
        let (its, w) = sample();
        let tiny: Vec<(f32, f32)> = vec![(1.0, 0.0); 3];
        let d = layout(&its, &tiny, 0.0, 590.0, (800.0, 600.0));
        assert_eq!(d.w, MIN_W);
        assert!(d.y + d.h <= 600.0 + 1e-4);
        let _ = w;
        assert_eq!(d.rows.len(), 3);
        assert!(layout(items(5), &[], 0.0, 32.0, (800.0, 600.0)).h == 0.0);
    }
}
