//! Blender-style dark theme palette (0xRRGGBB), approximating Blender's default dark UI theme.
//! All UI colors go through here so the whole look can be tuned in one place.
#![allow(dead_code)]

/// Viewport clear / 3D viewport background.
pub const VIEWPORT_BG: u32 = 0x3d3d3d;
/// Panel and header background (Properties-editor style grey).
pub const PANEL_BG: u32 = 0x303030;
pub const HEADER_BG: u32 = 0x303030;
/// Area borders and separators.
pub const BORDER: u32 = 0x1d1d1d;
/// Popup / overlay background (menus, HUD).
pub const MENU_BG: u32 = 0x181818;
/// Regular label text, dimmed label text, text on a selected widget.
pub const TEXT: u32 = 0xe6e6e6;
pub const TEXT_DIM: u32 = 0x9d9d9d;
pub const TEXT_SEL: u32 = 0xffffff;
/// Regular widget fill and outline.
pub const WIDGET: u32 = 0x545454;
pub const WIDGET_OUTLINE: u32 = 0x3d3d3d;
/// Selected / active widget (Blender's blue).
pub const ACCENT: u32 = 0x4772b3;
/// Active-object orange.
pub const ORANGE: u32 = 0xffaa40;
/// Neutral stat bars.
pub const NEUTRAL: u32 = 0x6b6b6b;
/// Error / warning red.
pub const RED: u32 = 0xd9534f;
/// Axis colors (X, Y, Z), as on Blender's navigation gizmo.
pub const AXIS_X: u32 = 0xff3653;
pub const AXIS_Y: u32 = 0x8bdc00;
pub const AXIS_Z: u32 = 0x2c8fff;
/// Sculpt brush-radius ring drawn over the viewport.
pub const HUD_HIGHLIGHT: u32 = 0xffcc33;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_highlight_is_a_24_bit_color() {
        assert_eq!(HUD_HIGHLIGHT, 0xffcc33);
        assert!(HUD_HIGHLIGHT <= 0xffffff);
    }
}
