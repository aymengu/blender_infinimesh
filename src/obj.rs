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
