//! Pure enum-dropdown state machine: open/close, hover, keyboard Up/Down/Enter/Esc, outside click.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Up,
    Down,
    Enter,
    Esc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    None,
    Selected(usize),
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Dropdown {
    pub(crate) open: bool,
    pub(crate) hover: usize,
    pub(crate) count: usize,
}

impl Dropdown {
    pub(crate) fn new(count: usize) -> Self {
        Dropdown { open: false, hover: 0, count }
    }

    /// Open with the current value highlighted.
    pub(crate) fn open_at(&mut self, current: usize) {
        self.open = self.count > 0;
        self.hover = current.min(self.count.saturating_sub(1));
    }

    /// Up/Down move the highlight and never wrap; Enter selects it; Esc closes without a change.
    pub(crate) fn key(&mut self, k: Key) -> Event {
        if !self.open {
            return Event::None;
        }
        match k {
            Key::Up => self.hover = self.hover.saturating_sub(1),
            Key::Down => self.hover = (self.hover + 1).min(self.count.saturating_sub(1)),
            Key::Enter => {
                self.open = false;
                return Event::Selected(self.hover);
            }
            Key::Esc => {
                self.open = false;
                return Event::Closed;
            }
        }
        Event::None
    }

    pub(crate) fn hover_item(&mut self, i: Option<usize>) {
        if let Some(i) = i.filter(|&i| i < self.count) {
            self.hover = i;
        }
    }

    /// Click at `item` (Some = on a list row, None = outside the list).
    pub(crate) fn click(&mut self, item: Option<usize>) -> Event {
        if !self.open {
            return Event::None;
        }
        self.open = false;
        match item.filter(|&i| i < self.count) {
            Some(i) => Event::Selected(i),
            None => Event::Closed,
        }
    }
}

/// Row index under point `p` for a list whose first row starts at (x, y), `w` wide, rows `row_h` tall.
pub(crate) fn item_at(x: f32, y: f32, w: f32, row_h: f32, count: usize, p: (f32, f32)) -> Option<usize> {
    if !(row_h > 0.0) || p.0 < x || p.0 >= x + w || p.1 < y {
        return None;
    }
    let i = ((p.1 - y) / row_h) as usize;
    (i < count).then_some(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_never_wrap() {
        let mut d = Dropdown::new(3);
        d.open_at(0);
        d.key(Key::Up);
        assert_eq!(d.hover, 0);
        d.key(Key::Down);
        d.key(Key::Down);
        d.key(Key::Down);
        assert_eq!(d.hover, 2);
    }

    #[test]
    fn esc_closes_without_selecting() {
        let mut d = Dropdown::new(3);
        d.open_at(1);
        assert_eq!(d.key(Key::Esc), Event::Closed);
        assert!(!d.open);
    }

    #[test]
    fn enter_selects_hovered() {
        let mut d = Dropdown::new(4);
        d.open_at(1);
        d.key(Key::Down);
        assert_eq!(d.key(Key::Enter), Event::Selected(2));
        assert!(!d.open);
        assert_eq!(d.key(Key::Enter), Event::None);
    }

    #[test]
    fn outside_click_closes_and_row_click_selects() {
        let mut d = Dropdown::new(3);
        d.open_at(0);
        assert_eq!(d.click(None), Event::Closed);
        d.open_at(0);
        assert_eq!(d.click(Some(2)), Event::Selected(2));
        d.open_at(0);
        assert_eq!(d.click(Some(9)), Event::Closed);
    }

    #[test]
    fn empty_never_opens_and_item_at_maps_rows() {
        let mut d = Dropdown::new(0);
        d.open_at(0);
        assert!(!d.open);
        assert_eq!(item_at(10.0, 100.0, 80.0, 20.0, 3, (20.0, 141.0)), Some(2));
        assert_eq!(item_at(10.0, 100.0, 80.0, 20.0, 3, (20.0, 160.0)), None);
        assert_eq!(item_at(10.0, 100.0, 80.0, 20.0, 3, (5.0, 110.0)), None);
    }
}
