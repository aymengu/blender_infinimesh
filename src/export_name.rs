//! Pure file-name builder for mega exports (GLB/FBX), single file or numbered parts.

/// `part` is 0-based; `parts` is the total number of files.
pub(crate) fn export_file_name(ext: &str, total_nq: u64, part: usize, parts: usize) -> String {
    if parts <= 1 {
        format!("infinimesh_export_{}q.{}", total_nq, ext)
    } else {
        format!("infinimesh_export_{}q_part{}of{}.{}", total_nq, part + 1, parts, ext)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_file_has_no_part_suffix() {
        assert_eq!(export_file_name("glb", 1000, 0, 1), "infinimesh_export_1000q.glb");
    }

    #[test]
    fn parts_are_one_based() {
        assert_eq!(export_file_name("fbx", 5, 1, 3), "infinimesh_export_5q_part2of3.fbx");
    }
}
