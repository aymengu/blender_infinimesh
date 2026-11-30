//! Page-table entry packing for sparse displacement storage: tile slot index + resolution tier in one u32.
//! Layout: bits 31..28 = tier, bits 27..0 = tile index. `NO_TILE` (0xFFFFFFFF, matches brush.wgsl) is never produced.
//! Pure logic, no GPU access; not wired into rendering yet.
#![allow(dead_code)]

/// Reserved "no tile resident" entry; the shader compares against `0xFFFFFFFFu`.
pub(crate) const NO_TILE: u32 = 0xFFFF_FFFF;
const TILE_BITS: u32 = 28;
/// Largest tile slot index that fits.
pub(crate) const MAX_TILE: u32 = (1 << TILE_BITS) - 1;
/// Largest tier; 15 is excluded so tile=MAX_TILE never collides with NO_TILE.
pub(crate) const MAX_TIER: u32 = 14;

/// None when `tile > MAX_TILE` or `tier > MAX_TIER`.
pub(crate) fn pack_page(tile: u32, tier: u32) -> Option<u32> {
    if tile > MAX_TILE || tier > MAX_TIER {
        return None;
    }
    Some((tier << TILE_BITS) | tile)
}

/// (tile, tier), or None for `NO_TILE`.
pub(crate) fn unpack_page(entry: u32) -> Option<(u32, u32)> {
    if entry == NO_TILE {
        return None;
    }
    Some((entry & MAX_TILE, entry >> TILE_BITS))
}

#[cfg(test)]
mod page_pack {
    use super::*;

    #[test]
    fn round_trip() {
        for &tile in &[0, 1, 255, 65_535, 1 << 20, MAX_TILE - 1, MAX_TILE] {
            for tier in 0..=MAX_TIER {
                let e = pack_page(tile, tier).unwrap();
                assert_eq!(unpack_page(e), Some((tile, tier)));
            }
        }
    }

    #[test]
    fn limits_rejected() {
        assert_eq!(pack_page(MAX_TILE + 1, 0), None);
        assert_eq!(pack_page(0, MAX_TIER + 1), None);
        assert_eq!(pack_page(u32::MAX, u32::MAX), None);
    }

    #[test]
    fn no_tile_never_produced() {
        for tier in 0..=MAX_TIER + 2 {
            for &tile in &[0, 7, MAX_TILE, MAX_TILE + 1, u32::MAX] {
                assert_ne!(pack_page(tile, tier), Some(NO_TILE));
            }
        }
        assert_eq!(pack_page(MAX_TILE, MAX_TIER), Some(0xEFFF_FFFF));
    }

    #[test]
    fn no_tile_unpacks_to_none() {
        assert_eq!(unpack_page(NO_TILE), None);
        assert_eq!(NO_TILE, 0xFFFF_FFFF);
    }

    #[test]
    fn tier_zero_is_plain_index() {
        assert_eq!(pack_page(1234, 0), Some(1234));
    }
}
