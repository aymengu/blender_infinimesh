//! Pure 20px row layout for property panels: stacked rows, 2px gaps, collapsible sections.

pub(crate) const ROW_H: f32 = 20.0;
pub(crate) const ROW_GAP: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowRect {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
}

/// One entry of a panel: a section header (collapsible) or a plain row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Header { collapsed: bool },
    Row,
}

/// Rect of every item (None when hidden inside a collapsed section) and the total height used.
pub(crate) fn layout(x: f32, y: f32, w: f32, items: &[Item]) -> (Vec<Option<RowRect>>, f32) {
    let mut out = Vec::with_capacity(items.len());
    let mut cy = y;
    let mut hidden = false;
    for it in items {
        match *it {
            Item::Header { collapsed } => {
                out.push(Some(RowRect { x, y: cy, w, h: ROW_H }));
                cy += ROW_H + ROW_GAP;
                hidden = collapsed;
            }
            Item::Row if hidden => out.push(None),
            Item::Row => {
                out.push(Some(RowRect { x, y: cy, w, h: ROW_H }));
                cy += ROW_H + ROW_GAP;
            }
        }
    }
    let total = if cy > y { cy - y - ROW_GAP } else { 0.0 };
    (out, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_stack_with_gap() {
        let (r, h) = layout(10.0, 100.0, 200.0, &[Item::Row, Item::Row, Item::Row]);
        assert_eq!(r[0].unwrap().y, 100.0);
        assert_eq!(r[1].unwrap().y, 122.0);
        assert_eq!(r[2].unwrap().y, 144.0);
        assert_eq!(r[2].unwrap().h, ROW_H);
        assert_eq!(h, 64.0);
    }

    #[test]
    fn collapsed_section_hides_rows_until_next_header() {
        let items = [Item::Header { collapsed: true }, Item::Row, Item::Row, Item::Header { collapsed: false }, Item::Row];
        let (r, h) = layout(0.0, 0.0, 50.0, &items);
        assert!(r[1].is_none() && r[2].is_none());
        assert_eq!(r[3].unwrap().y, 22.0);
        assert_eq!(r[4].unwrap().y, 44.0);
        assert_eq!(h, 64.0);
    }

    #[test]
    fn empty_is_zero_height() {
        assert_eq!(layout(0.0, 0.0, 10.0, &[]).1, 0.0);
    }
}
