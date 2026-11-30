//! Blender-style dark theme palette (0xRRGGBB), values copied from the `Blender 6.0 UI.html` spec (palette: #0c0c0c gaps, #1d1d1d areas, #2b2b2b headers/widgets, #3d6fe0 accent, #f5792a active orange).
//! All UI colors go through here so the whole look can be tuned in one place.
#![allow(dead_code)]

/// Viewport clear / 3D viewport background.
pub const VIEWPORT_BG: u32 = 0x1d1d1d;
/// Panel and header background (Properties-editor style grey).
pub const PANEL_BG: u32 = 0x1d1d1d;
pub const HEADER_BG: u32 = 0x2b2b2b;
/// Area borders and separators.
pub const BORDER: u32 = 0x0c0c0c;
/// Popup / overlay background (menus, HUD).
pub const MENU_BG: u32 = 0x1b1b1b;
/// Regular label text, dimmed label text, text on a selected widget.
pub const TEXT: u32 = 0xe4e4e4;
pub const TEXT_DIM: u32 = 0x8c8c8c;
pub const TEXT_SEL: u32 = 0xffffff;
/// Regular widget fill and outline.
pub const WIDGET: u32 = 0x2b2b2b;
pub const WIDGET_OUTLINE: u32 = 0x3d3d3d;
/// Selected / active widget (Blender's blue).
pub const ACCENT: u32 = 0x3d6fe0;
/// Active-object orange.
pub const ORANGE: u32 = 0xf5792a;
/// Neutral stat bars.
pub const NEUTRAL: u32 = 0x3a3a3a;
/// Error / warning red.
pub const RED: u32 = 0xd9534f;
/// Axis colors (X, Y, Z), as on Blender's navigation gizmo.
pub const AXIS_X: u32 = 0xff3653;
pub const AXIS_Y: u32 = 0x8bdc00;
pub const AXIS_Z: u32 = 0x2c8fff;
/// Sculpt brush-radius ring drawn over the viewport.
pub const HUD_HIGHLIGHT: u32 = 0xffcc33;

/// Lighten (`amount` > 0) or darken (`amount` < 0) a 0xRRGGBB color by moving each
/// channel toward white or black by that fraction (clamped to -1..=1).
pub fn shade(rgb: u32, amount: f32) -> u32 {
    let a = if amount.is_nan() { 0.0 } else { amount.clamp(-1.0, 1.0) };
    let ch = |shift: u32| -> u32 {
        let c = ((rgb >> shift) & 0xff) as f32;
        let t = if a >= 0.0 { 255.0 } else { 0.0 };
        (c + (t - c) * a.abs()).round().clamp(0.0, 255.0) as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Widget fill under the cursor (slightly lighter) and while pressed (slightly darker).
pub fn hover(rgb: u32) -> u32 {
    shade(rgb, 0.12)
}
pub fn pressed(rgb: u32) -> u32 {
    shade(rgb, -0.12)
}

/// Dropdown popup (Blender 6.0 UI.html `.mmn`): background, hover row, shortcut text, separator, text.
pub const POPUP_BG: u32 = 0x1b1b1b;
pub const POPUP_HOVER: u32 = 0x3d6fe0;
pub const POPUP_SHORTCUT: u32 = 0x8c8c8c;
pub const POPUP_SEP: u32 = 0x333333;
pub const POPUP_SHORTCUT_HOT: u32 = 0xd6e0ff;
pub const POPUP_TEXT: u32 = 0xe4e4e4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_ui_spec_tokens()
    {
        assert_eq!((BORDER, VIEWPORT_BG, PANEL_BG, HEADER_BG), (0x0c0c0c, 0x1d1d1d, 0x1d1d1d, 0x2b2b2b));
        assert_eq!((ACCENT, ORANGE, POPUP_BG, POPUP_HOVER), (0x3d6fe0, 0xf5792a, 0x1b1b1b, 0x3d6fe0));
    }

    #[test]
    fn hud_highlight_is_a_24_bit_color() {
        assert_eq!(HUD_HIGHLIGHT, 0xffcc33);
        assert!(HUD_HIGHLIGHT <= 0xffffff);
    }

    #[test]
    fn shade_endpoints_and_identity() {
        assert_eq!(shade(0x123456, 0.0), 0x123456);
        assert_eq!(shade(0x123456, 1.0), 0xffffff);
        assert_eq!(shade(0x123456, -1.0), 0x000000);
        assert_eq!(shade(0x808080, f32::NAN), 0x808080);
    }

    #[test]
    fn shade_clamps_and_moves_each_channel() {
        assert_eq!(shade(0x808080, 5.0), 0xffffff);
        assert_eq!(shade(0x808080, -5.0), 0x000000);
        assert_eq!(shade(0x000000, 0.5), 0x808080);
        assert_eq!(shade(0xffffff, -0.5), 0x808080);
        assert_eq!(shade(0xff0000, 0.5), 0xff8080);
    }

    #[test]
    fn hover_is_lighter_and_pressed_is_darker() {
        let w = WIDGET;
        assert!((hover(w) & 0xff) > (w & 0xff));
        assert!((pressed(w) & 0xff) < (w & 0xff));
        assert_eq!(hover(0xffffff), 0xffffff);
        assert_eq!(pressed(0x000000), 0x000000);
    }
}
