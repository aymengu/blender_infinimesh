//! Shading-mode pie menu model (pure logic): direction-from-center pick with dead zone, number-key pick.
use crate::shading_mode::ShadingMode;

/// Pointer distance (UI px) from the pie center below which nothing is selected.
pub(crate) const DEAD_ZONE: f32 = 24.0;

/// Pie slots: left, down, right, up (screen space, y grows downward). `None` = empty slot.
pub(crate) const SLOTS: [Option<ShadingMode>; 4] =
    [Some(ShadingMode::Wireframe), Some(ShadingMode::Solid), Some(ShadingMode::LodHeat), None];

/// Slot index for a pointer offset (dx, dy) from the center; `None` inside the dead zone.
pub(crate) fn slot_at(dx: f32, dy: f32) -> Option<usize> {
    if dx * dx + dy * dy < DEAD_ZONE * DEAD_ZONE {
        return None;
    }
    Some(if dx.abs() >= dy.abs() {
        if dx < 0.0 { 0 } else { 2 }
    } else if dy > 0.0 {
        1
    } else {
        3
    })
}

/// Mode picked by pointer offset; `None` in the dead zone or on an empty slot.
pub(crate) fn pick_by_pointer(dx: f32, dy: f32) -> Option<ShadingMode> {
    slot_at(dx, dy).and_then(|i| SLOTS[i])
}

/// Mode picked by number key 1..=3 (order of `ShadingMode::ALL`); other keys are ignored.
pub(crate) fn pick_by_key(n: u8) -> Option<ShadingMode> {
    (n as usize).checked_sub(1).and_then(|i| ShadingMode::ALL.get(i).copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_zone_selects_nothing() {
        assert_eq!(pick_by_pointer(0.0, 0.0), None);
        assert_eq!(pick_by_pointer(DEAD_ZONE - 1.0, 0.0), None);
        assert_eq!(slot_at(DEAD_ZONE, 0.0), Some(2));
    }

    #[test]
    fn four_directions_map_to_entries() {
        assert_eq!(pick_by_pointer(-50.0, 3.0), Some(ShadingMode::Wireframe));
        assert_eq!(pick_by_pointer(2.0, 50.0), Some(ShadingMode::Solid));
        assert_eq!(pick_by_pointer(50.0, -3.0), Some(ShadingMode::LodHeat));
        assert_eq!(pick_by_pointer(1.0, -50.0), None);
        assert_eq!(slot_at(1.0, -50.0), Some(3));
    }

    #[test]
    fn keys_pick_in_order_and_out_of_range_ignored() {
        assert_eq!(pick_by_key(1), Some(ShadingMode::Solid));
        assert_eq!(pick_by_key(2), Some(ShadingMode::Wireframe));
        assert_eq!(pick_by_key(3), Some(ShadingMode::LodHeat));
        assert_eq!(pick_by_key(0), None);
        assert_eq!(pick_by_key(4), None);
    }
}
