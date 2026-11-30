use crate::*;

pub(crate) fn load_obj(path: &Path) -> Result<Mesh, String> {
    // Streamed: a multi-GB OBJ is never held in memory as one String.
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut rd = std::io::BufReader::with_capacity(8 << 20, f);
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let (mut pos, mut faces) = (Vec::new(), Vec::new());
    loop {
        buf.clear();
        match std::io::BufRead::read_until(&mut rd, b'\n', &mut buf) {
            Ok(0) => break,
            Ok(_) => obj_line(&String::from_utf8_lossy(&buf), &mut pos, &mut faces),
            Err(e) => return Err(e.to_string()),
        }
    }
    build_mesh(pos, faces)
}

pub(crate) fn load_obj_str(text: &str) -> Result<Mesh, String> {
    let mut pos: Vec<Vec3> = Vec::new();
    let mut faces: Vec<Vec<u32>> = Vec::new();
    for line in text.lines() {
        obj_line(line, &mut pos, &mut faces);
    }
    build_mesh(pos, faces)
}

pub(crate) fn obj_line(line: &str, pos: &mut Vec<Vec3>, faces: &mut Vec<Vec<u32>>) {
    let mut it = line.split_whitespace();
    match it.next() {
        Some("v") => {
            let c: Vec<f32> = it.take(3).filter_map(|s| s.parse().ok()).collect();
            if c.len() == 3 {
                pos.push(Vec3::new(c[0], c[1], c[2]));
            }
        }
        Some("f") => {
            let mut f: Vec<u32> = Vec::new();
            for tok in it {
                let idx = tok.split('/').next().unwrap_or("");
                if let Ok(i) = idx.parse::<i64>() {
                    let n = pos.len() as i64;
                    let k = if i > 0 { i - 1 } else { n + i };
                    if k >= 0 && k < n {
                        f.push(k as u32);
                    }
                }
            }
            if f.len() >= 3 {
                faces.push(f);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> (Vec<Vec3>, Vec<Vec<u32>>) {
        let (mut p, mut f) = (Vec::new(), Vec::new());
        for l in text.lines() {
            obj_line(l, &mut p, &mut f);
        }
        (p, f)
    }

    #[test]
    fn vertex_and_face_lines() {
        let (p, f) = parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n");
        assert_eq!(p, vec![Vec3::ZERO, Vec3::X, Vec3::new(1.0, 1.0, 0.0)]);
        assert_eq!(f, vec![vec![0, 1, 2]]);
    }

    #[test]
    fn slash_forms_use_first_index() {
        let (_, f) = parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1/1/1 2//2 3/3 4\n");
        assert_eq!(f, vec![vec![0, 1, 2, 3]]);
    }

    #[test]
    fn negative_indices_are_relative() {
        let (_, f) = parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nf -3 -2 -1\n");
        assert_eq!(f, vec![vec![0, 1, 2]]);
    }

    #[test]
    fn comments_blank_and_unknown_lines_ignored() {
        let (p, f) = parse("# comment\n\nvn 0 0 1\nvt 0 0\no name\ns off\nv 1 2 3\n");
        assert_eq!(p, vec![Vec3::new(1.0, 2.0, 3.0)]);
        assert!(f.is_empty());
    }

    #[test]
    fn bad_vertices_and_faces_are_dropped() {
        let (p, f) = parse("v 1 2\nv a b c\nv 0 0 0\nv 1 0 0\nf 1 2\nf 1 2 9\nf 1 x 2\n");
        assert_eq!(p.len(), 2);
        assert!(f.is_empty());
    }

    #[test]
    fn load_str_without_geometry_is_error() {
        assert!(load_obj_str("").is_err());
        assert!(load_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\n").is_err());
    }

    #[test]
    fn load_str_quad_and_triangle() {
        let q = load_obj_str("v 0 0 0\nv 2 0 0\nv 2 2 0\nv 0 2 0\nf 1 2 3 4\n").unwrap();
        assert!(!q.quads.is_empty());
        assert!(q.quads.iter().flatten().all(|&i| (i as usize) < q.pos.len()));
        assert!(q.pos.iter().all(|p| p.length() <= 1.0 + 1e-5), "normalised to unit sphere");
        let t = load_obj_str("v 0 0 0\nv 2 0 0\nv 0 2 0\nf 1 2 3\n").unwrap();
        assert!(!t.quads.is_empty());
        assert!(t.quads.iter().flatten().all(|&i| (i as usize) < t.pos.len()));
        assert_eq!(t.nrm.len(), t.pos.len());
    }
}
