//! Menu bar dropdown contents (pure data). Ids are decoupled from main.rs `Action`; the wiring PR maps them.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemId {
    SaveMpz,
    LoadMpz,
    SaveSculpt,
    LoadSculpt,
    Undo,
    ResetSculpt,
    ToggleSculpt,
    ToggleDeform,
    CycleBrush,
    ToggleNoise,
    ShadeSolid,
    ShadeWire,
    ShadeHeat,
    ToggleLod,
    ToggleAuto,
    ToggleVsync,
    ResetCamera,
    FrameAll,
    ExportGltf(u32),
    ExportFbx(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Entry { id: ItemId, label: &'static str, shortcut: &'static str },
    Separator,
}

const fn e(id: ItemId, label: &'static str, shortcut: &'static str) -> Item {
    Item::Entry { id, label, shortcut }
}

pub(crate) const TITLES: [&str; 6] = ["File", "Edit", "Sculpt", "View", "Export", "Help"];

const FILE: [Item; 5] = [
    e(ItemId::SaveMpz, "Save .mpz", "F10"),
    e(ItemId::LoadMpz, "Load .mpz", ""),
    Item::Separator,
    e(ItemId::SaveSculpt, "Save sculpt", "F5"),
    e(ItemId::LoadSculpt, "Load sculpt", "F9"),
];
const EDIT: [Item; 2] = [e(ItemId::Undo, "Undo", "Ctrl+Z"), e(ItemId::ResetSculpt, "Reset sculpt", "X")];
const SCULPT: [Item; 4] = [
    e(ItemId::ToggleSculpt, "Sculpt mode", "S"),
    e(ItemId::ToggleDeform, "Deform mode", "G"),
    e(ItemId::CycleBrush, "Next brush", "B"),
    e(ItemId::ToggleNoise, "Noise displacement", "D"),
];
const VIEW: [Item; 10] = [
    e(ItemId::ShadeSolid, "Solid", ""),
    e(ItemId::ShadeWire, "Wireframe", "W"),
    e(ItemId::ShadeHeat, "LOD heat", "H"),
    Item::Separator,
    e(ItemId::ToggleLod, "Adaptive LOD", "L"),
    e(ItemId::ToggleAuto, "Auto subdivision", ""),
    e(ItemId::ToggleVsync, "VSync", "V"),
    Item::Separator,
    e(ItemId::ResetCamera, "Reset camera", "R"),
    e(ItemId::FrameAll, "Frame all", "Home"),
];
const EXPORT: [Item; 7] = [
    e(ItemId::ExportGltf(1_000_000), "glTF 1M", ""),
    e(ItemId::ExportGltf(10_000_000), "glTF 10M", ""),
    e(ItemId::ExportGltf(100_000_000), "glTF 100M", ""),
    Item::Separator,
    e(ItemId::ExportFbx(1_000_000), "FBX 1M", ""),
    e(ItemId::ExportFbx(10_000_000), "FBX 10M", ""),
    e(ItemId::ExportFbx(100_000_000), "FBX 100M", ""),
];

/// Items of menu `i` (index into `TITLES`); empty for Help or out of range.
pub(crate) fn items(i: usize) -> &'static [Item] {
    match i {
        0 => &FILE,
        1 => &EDIT,
        2 => &SCULPT,
        3 => &VIEW,
        4 => &EXPORT,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(i: usize) -> Vec<(ItemId, &'static str, &'static str)> {
        items(i)
            .iter()
            .filter_map(|it| match *it {
                Item::Entry { id, label, shortcut } => Some((id, label, shortcut)),
                Item::Separator => None,
            })
            .collect()
    }

    #[test]
    fn menus_non_empty_except_help() {
        for i in 0..5 {
            assert!(!entries(i).is_empty(), "{}", TITLES[i]);
        }
        assert!(items(5).is_empty() && items(99).is_empty());
    }

    #[test]
    fn labels_and_ids_unique_and_no_edge_separators() {
        let mut ids = Vec::new();
        for i in 0..5 {
            let es = entries(i);
            let mut l: Vec<_> = es.iter().map(|e| e.1).collect();
            l.sort();
            l.dedup();
            assert_eq!(l.len(), es.len(), "dup label in {}", TITLES[i]);
            for e in es {
                assert!(!ids.contains(&e.0), "dup id {:?}", e.0);
                ids.push(e.0);
            }
            let it = items(i);
            assert!(it.first() != Some(&Item::Separator) && it.last() != Some(&Item::Separator));
        }
    }

    #[test]
    fn shortcuts_match_keys_in_main() {
        let src = include_str!("main.rs");
        for i in 0..5 {
            for (_, label, sc) in entries(i) {
                if sc.is_empty() {
                    continue;
                }
                let key = sc.rsplit('+').next().unwrap();
                let code = if key.len() == 1 { format!("KeyCode::Key{key}") } else { format!("KeyCode::{key}") };
                assert!(src.contains(&code), "{label}: no {code} in main.rs");
            }
        }
    }
}
