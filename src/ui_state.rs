//! Pure widget interaction state: hover / pressed / disabled from mouse input, and the fill each state uses.
//! No GPU or UI state; callers feed it hit-test results.
use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WidgetState {
    Normal,
    Hover,
    Pressed,
    Disabled,
}

/// Disabled wins over everything; a pressed widget stays pressed even when the cursor leaves it (drag-off),
/// and press beats hover.
pub(crate) fn widget_state(hovered: bool, pressed: bool, enabled: bool) -> WidgetState {
    if !enabled {
        WidgetState::Disabled
    } else if pressed {
        WidgetState::Pressed
    } else if hovered {
        WidgetState::Hover
    } else {
        WidgetState::Normal
    }
}

/// Widget background for a state, derived from `base` through the theme shade helpers.
pub(crate) fn fill_for(state: WidgetState, base: u32) -> u32 {
    match state {
        WidgetState::Normal => base,
        WidgetState::Hover => theme::hover(base),
        WidgetState::Pressed => theme::pressed(base),
        WidgetState::Disabled => theme::shade(base, -0.3),
    }
}

/// Text color: disabled uses the dim text color, everything else the normal one.
pub(crate) fn text_for(state: WidgetState, normal: u32, dim: u32) -> u32 {
    if state == WidgetState::Disabled { dim } else { normal }
}

/// Only enabled, hovered or pressed widgets react to the mouse.
pub(crate) fn is_hot(state: WidgetState) -> bool {
    matches!(state, WidgetState::Hover | WidgetState::Pressed)
}

/// A click fires on release only if the widget was pressed, is enabled, and the cursor is still over it.
pub(crate) fn release_activates(was_pressed: bool, hovered_at_release: bool, enabled: bool) -> bool {
    enabled && was_pressed && hovered_at_release
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_never_hot() {
        for h in [false, true] {
            for p in [false, true] {
                let s = widget_state(h, p, false);
                assert_eq!(s, WidgetState::Disabled);
                assert!(!is_hot(s));
            }
        }
    }

    #[test]
    fn press_beats_hover() {
        assert_eq!(widget_state(true, true, true), WidgetState::Pressed);
        assert_eq!(widget_state(false, true, true), WidgetState::Pressed);
        assert_eq!(widget_state(true, false, true), WidgetState::Hover);
        assert_eq!(widget_state(false, false, true), WidgetState::Normal);
    }

    #[test]
    fn release_outside_does_not_activate() {
        assert!(release_activates(true, true, true));
        assert!(!release_activates(true, false, true));
        assert!(!release_activates(false, true, true));
        assert!(!release_activates(true, true, false));
    }

    #[test]
    fn fills_follow_theme_shades() {
        let b = theme::WIDGET;
        assert_eq!(fill_for(WidgetState::Normal, b), b);
        assert_eq!(fill_for(WidgetState::Hover, b), theme::hover(b));
        assert_eq!(fill_for(WidgetState::Pressed, b), theme::pressed(b));
        assert_ne!(fill_for(WidgetState::Disabled, b), b);
        assert_eq!(text_for(WidgetState::Disabled, 1, 2), 2);
        assert_eq!(text_for(WidgetState::Hover, 1, 2), 1);
    }
}
