//! Pure menu-bar state machine: click opens a menu, hover switches while one is open,
//! clicking the open menu again, Esc or an outside click closes it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    None,
    Opened(usize),
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MenuBar {
    pub(crate) count: usize,
    pub(crate) open: Option<usize>,
}

impl MenuBar {
    pub(crate) fn new(count: usize) -> Self {
        MenuBar { count, open: None }
    }

    /// Click at a menu title (Some = on title `i`, None = anywhere else).
    pub(crate) fn click(&mut self, title: Option<usize>) -> Event {
        match title.filter(|&i| i < self.count) {
            Some(i) if self.open == Some(i) => {
                self.open = None;
                Event::Closed
            }
            Some(i) => {
                self.open = Some(i);
                Event::Opened(i)
            }
            None => self.close(),
        }
    }

    /// Hover over a title: only switches the open menu, never opens one from closed.
    pub(crate) fn hover(&mut self, title: Option<usize>) -> Event {
        match (self.open, title.filter(|&i| i < self.count)) {
            (Some(o), Some(i)) if o != i => {
                self.open = Some(i);
                Event::Opened(i)
            }
            _ => Event::None,
        }
    }

    pub(crate) fn esc(&mut self) -> Event {
        self.close()
    }

    fn close(&mut self) -> Event {
        if self.open.take().is_some() {
            Event::Closed
        } else {
            Event::None
        }
    }
}

/// Title index under `p` for titles laid out left to right from `x` with widths `widths`
/// and `gap` between them, in a bar starting at `y` that is `h` tall.
pub(crate) fn title_at(x: f32, y: f32, h: f32, gap: f32, widths: &[f32], p: (f32, f32)) -> Option<usize> {
    if p.1 < y || p.1 >= y + h {
        return None;
    }
    let mut cur = x;
    for (i, &w) in widths.iter().enumerate() {
        if p.0 >= cur && p.0 < cur + w {
            return Some(i);
        }
        cur += w + gap;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_opens_and_second_click_closes() {
        let mut m = MenuBar::new(3);
        assert_eq!(m.click(Some(1)), Event::Opened(1));
        assert_eq!(m.open, Some(1));
        assert_eq!(m.click(Some(1)), Event::Closed);
        assert_eq!(m.open, None);
    }

    #[test]
    fn hover_switches_only_while_open() {
        let mut m = MenuBar::new(3);
        assert_eq!(m.hover(Some(2)), Event::None);
        assert_eq!(m.open, None);
        m.click(Some(0));
        assert_eq!(m.hover(Some(2)), Event::Opened(2));
        assert_eq!(m.hover(Some(2)), Event::None);
        assert_eq!(m.hover(None), Event::None);
        assert_eq!(m.open, Some(2));
    }

    #[test]
    fn esc_and_outside_click_close() {
        let mut m = MenuBar::new(2);
        m.click(Some(0));
        assert_eq!(m.esc(), Event::Closed);
        assert_eq!(m.esc(), Event::None);
        m.click(Some(1));
        assert_eq!(m.click(None), Event::Closed);
        assert_eq!(m.open, None);
    }

    #[test]
    fn out_of_range_title_is_outside() {
        let mut m = MenuBar::new(2);
        m.click(Some(0));
        assert_eq!(m.click(Some(7)), Event::Closed);
    }

    #[test]
    fn title_hit_test() {
        let w = [40.0, 50.0];
        assert_eq!(title_at(10.0, 0.0, 24.0, 4.0, &w, (20.0, 5.0)), Some(0));
        assert_eq!(title_at(10.0, 0.0, 24.0, 4.0, &w, (52.0, 5.0)), None);
        assert_eq!(title_at(10.0, 0.0, 24.0, 4.0, &w, (55.0, 5.0)), Some(1));
        assert_eq!(title_at(10.0, 0.0, 24.0, 4.0, &w, (20.0, 30.0)), None);
    }
}
