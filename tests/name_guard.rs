//! Name guard: the old product name and the `mega_` file-name prefix must not
//! appear in any `src/*` file (comment lines are ignored).

use std::fs;
use std::path::Path;

fn src_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            src_files(&p, out);
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "wgsl")) {
            out.push(p);
        }
    }
}

/// Offending `(file, line number, reason)` triples for one file's text.
fn violations(name: &str, text: &str) -> Vec<(String, usize, &'static str)> {
    let old_name = ["mega", "poly"].join("-");
    let old_prefix = ["mega", "_"].concat();
    let mut v = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with("//") {
            continue;
        }
        let low = line.to_lowercase();
        if low.contains(&old_name) {
            v.push((name.to_string(), i + 1, "old product name"));
        }
        // Legacy export file names are removed by issue #30; until then only
        // those exact format strings in main.rs are tolerated.
        let legacy = name.ends_with("main.rs") && line.contains(&["\"mega", "_export_"].concat());
        if low.contains(&old_prefix) && !legacy {
            v.push((name.to_string(), i + 1, "mega_ prefix"));
        }
    }
    v
}

#[test]
fn no_old_name_or_mega_prefix_in_src() {
    let mut files = Vec::new();
    src_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    assert!(files.len() > 5, "src scan found too few files");
    let mut bad = Vec::new();
    for f in &files {
        let text = fs::read_to_string(f).unwrap();
        bad.extend(violations(&f.display().to_string(), &text));
    }
    assert!(bad.is_empty(), "name guard violations: {bad:?}");
}

#[test]
fn guard_flags_old_name_and_prefix_outside_main() {
    let old = ["mega", "poly"].join("-");
    assert_eq!(violations("src/x.rs", &format!("let a = \"{old}\";")).len(), 1);
    let pre = format!("let f = \"{}export.glb\";", ["mega", "_"].concat());
    assert_eq!(violations("src/x.rs", &pre).len(), 1);
    assert_eq!(violations("src/x.rs", &format!("// {old} history")).len(), 0);
}
