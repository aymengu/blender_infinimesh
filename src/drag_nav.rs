//! Pure viewport drag-navigation decision (Blender-style: MMB orbit, Shift+MMB pan, Ctrl+MMB zoom).
//! Left/right drags stay as the app's existing fallbacks.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragMode {
    Orbit,
    Pan,
    Zoom,
    None,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Buttons {
    pub(crate) left: bool,
    pub(crate) right: bool,
    pub(crate) mid: bool,
}

/// `tool` = sculpt or deform is active (left drag belongs to the tool, right drag orbits).
pub(crate) fn drag_mode(b: Buttons, shift: bool, ctrl: bool, tool: bool) -> DragMode {
    if b.mid {
        return if ctrl {
            DragMode::Zoom
        } else if shift {
            DragMode::Pan
        } else {
            DragMode::Orbit
        };
    }
    if tool {
        return if b.right { DragMode::Orbit } else { DragMode::None };
    }
    if b.right || (b.left && shift) {
        DragMode::Pan
    } else if b.left {
        DragMode::Orbit
    } else {
        DragMode::None
    }
}

/// Distance scale for a vertical zoom drag of `dy` pixels (down = zoom out). Clamped per event.
pub(crate) fn zoom_factor(dy: f32) -> f32 {
    if !dy.is_finite() {
        return 1.0;
    }
    (1.0 + dy * 0.005).clamp(0.5, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(l: bool, r: bool, m: bool) -> Buttons {
        Buttons { left: l, right: r, mid: m }
    }

    #[test]
    fn mmb_modes() {
        assert_eq!(drag_mode(b(false, false, true), false, false, false), DragMode::Orbit);
        assert_eq!(drag_mode(b(false, false, true), true, false, false), DragMode::Pan);
        assert_eq!(drag_mode(b(false, false, true), false, true, false), DragMode::Zoom);
        assert_eq!(drag_mode(b(false, false, true), true, true, true), DragMode::Zoom);
    }

    #[test]
    fn mmb_works_while_a_tool_is_active() {
        assert_eq!(drag_mode(b(false, false, true), false, false, true), DragMode::Orbit);
    }

    #[test]
    fn legacy_left_right_fallbacks() {
        assert_eq!(drag_mode(b(true, false, false), false, false, false), DragMode::Orbit);
        assert_eq!(drag_mode(b(true, false, false), true, false, false), DragMode::Pan);
        assert_eq!(drag_mode(b(false, true, false), false, false, false), DragMode::Pan);
        assert_eq!(drag_mode(b(false, false, false), false, false, false), DragMode::None);
    }

    #[test]
    fn tool_owns_left_drag() {
        assert_eq!(drag_mode(b(true, false, false), false, false, true), DragMode::None);
        assert_eq!(drag_mode(b(true, false, false), true, false, true), DragMode::None);
        assert_eq!(drag_mode(b(false, true, false), false, false, true), DragMode::Orbit);
    }

    #[test]
    fn zoom_factor_sign_and_clamp() {
        assert!(zoom_factor(10.0) > 1.0 && zoom_factor(-10.0) < 1.0);
        assert_eq!(zoom_factor(1e6), 2.0);
        assert_eq!(zoom_factor(-1e6), 0.5);
        assert_eq!(zoom_factor(f32::NAN), 1.0);
        assert_eq!(zoom_factor(0.0), 1.0);
    }
}
