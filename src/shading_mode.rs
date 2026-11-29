//! Viewport shading mode as one value instead of two bools (`wire`, `heat`). Pure logic, no GPU.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShadingMode {
    Solid,
    Wireframe,
    LodHeat,
}

impl ShadingMode {
    pub(crate) const ALL: [ShadingMode; 3] = [ShadingMode::Solid, ShadingMode::Wireframe, ShadingMode::LodHeat];

    /// Wireframe wins over heat, matching the shader mode choice (wire 2, heat 1, shaded 0).
    pub(crate) fn from_flags(wire: bool, heat: bool) -> ShadingMode {
        if wire {
            ShadingMode::Wireframe
        } else if heat {
            ShadingMode::LodHeat
        } else {
            ShadingMode::Solid
        }
    }

    /// (wire, heat) flags for this mode.
    pub(crate) fn flags(self) -> (bool, bool) {
        (self == ShadingMode::Wireframe, self == ShadingMode::LodHeat)
    }

    pub(crate) fn index(self) -> u32 {
        self as u32
    }

    pub(crate) fn from_index(i: u32) -> ShadingMode {
        Self::ALL.get(i as usize).copied().unwrap_or(ShadingMode::Solid)
    }

    /// Next mode in Solid -> Wireframe -> LodHeat order; skips Wireframe when the GPU lacks line polygon mode.
    pub(crate) fn next(self, wire_supported: bool) -> ShadingMode {
        let mut m = self;
        for _ in 0..Self::ALL.len() {
            m = Self::from_index((m.index() + 1) % Self::ALL.len() as u32);
            if m != ShadingMode::Wireframe || wire_supported {
                return m;
            }
        }
        ShadingMode::Solid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_round_trip() {
        for m in ShadingMode::ALL {
            let (w, h) = m.flags();
            assert_eq!(ShadingMode::from_flags(w, h), m);
        }
        assert_eq!(ShadingMode::from_flags(true, true), ShadingMode::Wireframe);
    }

    #[test]
    fn cycle_order() {
        assert_eq!(ShadingMode::Solid.next(true), ShadingMode::Wireframe);
        assert_eq!(ShadingMode::Wireframe.next(true), ShadingMode::LodHeat);
        assert_eq!(ShadingMode::LodHeat.next(true), ShadingMode::Solid);
    }

    #[test]
    fn cycle_skips_wireframe_when_unsupported() {
        assert_eq!(ShadingMode::Solid.next(false), ShadingMode::LodHeat);
        assert_eq!(ShadingMode::LodHeat.next(false), ShadingMode::Solid);
    }

    #[test]
    fn index_matches_switcher_order_and_clamps() {
        assert_eq!(ShadingMode::Wireframe.index(), 1);
        assert_eq!(ShadingMode::from_index(2), ShadingMode::LodHeat);
        assert_eq!(ShadingMode::from_index(9), ShadingMode::Solid);
    }
}
