//! File names for GLB/FBX exports. Pure logic, no GPU.

/// `infinimesh_export_<n>q.<ext>` for one part, `infinimesh_export_<n>q_part<i>of<k>.<ext>` for several.
/// `part` is zero-based; the name shows it one-based. `ext` is given without the dot.
#[allow(dead_code)]
pub(crate) fn export_file_name(total_quads: u64, part: u32, parts: u32, ext: &str) -> String {
    if parts <= 1 {
        format!("infinimesh_export_{}q.{}", total_quads, ext)
    } else {
        format!("infinimesh_export_{}q_part{}of{}.{}", total_quads, part + 1, parts, ext)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_part() {
        assert_eq!(export_file_name(1200, 0, 1, "glb"), "infinimesh_export_1200q.glb");
        assert_eq!(export_file_name(1200, 0, 0, "fbx"), "infinimesh_export_1200q.fbx");
    }

    #[test]
    fn multi_part_is_one_based() {
        assert_eq!(export_file_name(5, 0, 3, "glb"), "infinimesh_export_5q_part1of3.glb");
        assert_eq!(export_file_name(5, 2, 3, "fbx"), "infinimesh_export_5q_part3of3.fbx");
    }

    #[test]
    fn no_legacy_prefix() {
        assert!(!export_file_name(1, 0, 2, "glb").starts_with("mega"));
    }
}
