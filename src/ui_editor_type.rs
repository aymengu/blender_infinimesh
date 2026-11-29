//! Editor-type enum (what an area shows) and its header dropdown model, built on `ui_dropdown`.

use crate::ui_dropdown::{Dropdown, Event, Key};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EditorType {
    Viewport3D,
    Outliner,
    Properties,
    Timeline,
}

impl EditorType {
    pub(crate) const ALL: [EditorType; 4] =
        [EditorType::Viewport3D, EditorType::Outliner, EditorType::Properties, EditorType::Timeline];

    pub(crate) fn label(self) -> &'static str {
        match self {
            EditorType::Viewport3D => "3D Viewport",
            EditorType::Outliner => "Outliner",
            EditorType::Properties => "Properties",
            EditorType::Timeline => "Timeline",
        }
    }

    pub(crate) fn index(self) -> usize {
        Self::ALL.iter().position(|&e| e == self).unwrap_or(0)
    }

    pub(crate) fn from_index(i: usize) -> Option<EditorType> {
        Self::ALL.get(i).copied()
    }
}

/// Result of feeding input to the editor-type dropdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeEvent {
    None,
    Selected(EditorType),
    Closed,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct EditorTypeMenu {
    pub(crate) current: EditorType,
    pub(crate) dd: Dropdown,
}

impl EditorTypeMenu {
    pub(crate) fn new(current: EditorType) -> Self {
        EditorTypeMenu { current, dd: Dropdown::new(EditorType::ALL.len()) }
    }

    pub(crate) fn open(&mut self) {
        self.dd.open_at(self.current.index());
    }

    fn map(&mut self, e: Event) -> TypeEvent {
        match e {
            Event::None => TypeEvent::None,
            Event::Closed => TypeEvent::Closed,
            Event::Selected(i) => match EditorType::from_index(i) {
                Some(t) => {
                    self.current = t;
                    TypeEvent::Selected(t)
                }
                None => TypeEvent::Closed,
            },
        }
    }

    pub(crate) fn key(&mut self, k: Key) -> TypeEvent {
        let e = self.dd.key(k);
        self.map(e)
    }

    pub(crate) fn click(&mut self, item: Option<usize>) -> TypeEvent {
        let e = self.dd.click(item);
        self.map(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_index_round_trip() {
        let l: Vec<_> = EditorType::ALL.iter().map(|e| e.label()).collect();
        assert_eq!(l, ["3D Viewport", "Outliner", "Properties", "Timeline"]);
        for e in EditorType::ALL {
            assert_eq!(EditorType::from_index(e.index()), Some(e));
        }
        assert_eq!(EditorType::from_index(4), None);
    }

    #[test]
    fn open_highlights_current() {
        let mut m = EditorTypeMenu::new(EditorType::Properties);
        m.open();
        assert!(m.dd.open);
        assert_eq!(m.dd.hover, 2);
    }

    #[test]
    fn keyboard_selection_returns_enum() {
        let mut m = EditorTypeMenu::new(EditorType::Viewport3D);
        m.open();
        m.key(Key::Down);
        assert_eq!(m.key(Key::Enter), TypeEvent::Selected(EditorType::Outliner));
        assert_eq!(m.current, EditorType::Outliner);
    }

    #[test]
    fn click_selects_and_outside_or_esc_keeps_current() {
        let mut m = EditorTypeMenu::new(EditorType::Viewport3D);
        m.open();
        assert_eq!(m.click(Some(3)), TypeEvent::Selected(EditorType::Timeline));
        m.open();
        assert_eq!(m.click(None), TypeEvent::Closed);
        m.open();
        assert_eq!(m.key(Key::Esc), TypeEvent::Closed);
        assert_eq!(m.current, EditorType::Timeline);
    }
}
