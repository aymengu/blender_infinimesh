//! Numpad pan/zoom steps (pure logic): Ctrl+4/6/8/2 pan, numpad +/- zoom.

pub(crate) const PAN_STEP: f32 = 0.1;
pub(crate) const ZOOM_STEP: f32 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumpadKey {
    Digit(u8),
    Plus,
    Minus,
}

/// Camera delta: pan in fractions of the view size (+x right, +y up), zoom as a distance multiplier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CamMove {
    Pan { dx: f32, dy: f32 },
    Zoom { dist_mul: f32 },
}

pub(crate) fn numpad_move(key: NumpadKey, ctrl: bool) -> Option<CamMove> {
    match (key, ctrl) {
        (NumpadKey::Digit(4), true) => Some(CamMove::Pan { dx: -PAN_STEP, dy: 0.0 }),
        (NumpadKey::Digit(6), true) => Some(CamMove::Pan { dx: PAN_STEP, dy: 0.0 }),
        (NumpadKey::Digit(8), true) => Some(CamMove::Pan { dx: 0.0, dy: PAN_STEP }),
        (NumpadKey::Digit(2), true) => Some(CamMove::Pan { dx: 0.0, dy: -PAN_STEP }),
        (NumpadKey::Plus, _) => Some(CamMove::Zoom { dist_mul: 1.0 / ZOOM_STEP }),
        (NumpadKey::Minus, _) => Some(CamMove::Zoom { dist_mul: ZOOM_STEP }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pan_directions() {
        assert_eq!(numpad_move(NumpadKey::Digit(4), true), Some(CamMove::Pan { dx: -PAN_STEP, dy: 0.0 }));
        assert_eq!(numpad_move(NumpadKey::Digit(6), true), Some(CamMove::Pan { dx: PAN_STEP, dy: 0.0 }));
        assert_eq!(numpad_move(NumpadKey::Digit(8), true), Some(CamMove::Pan { dx: 0.0, dy: PAN_STEP }));
        assert_eq!(numpad_move(NumpadKey::Digit(2), true), Some(CamMove::Pan { dx: 0.0, dy: -PAN_STEP }));
    }

    #[test]
    fn zoom_in_out_are_inverse() {
        let (Some(CamMove::Zoom { dist_mul: a }), Some(CamMove::Zoom { dist_mul: b })) =
            (numpad_move(NumpadKey::Plus, false), numpad_move(NumpadKey::Minus, false))
        else {
            panic!("zoom expected")
        };
        assert!(a < 1.0 && b > 1.0);
        assert!((a * b - 1.0).abs() < 1e-6);
    }

    #[test]
    fn unknown_keys_return_none() {
        assert_eq!(numpad_move(NumpadKey::Digit(4), false), None);
        assert_eq!(numpad_move(NumpadKey::Digit(5), true), None);
        assert_eq!(numpad_move(NumpadKey::Digit(0), false), None);
    }
}
