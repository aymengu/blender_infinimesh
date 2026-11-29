//! Theme guard: UI color calls outside src/theme.rs must use theme constants, never 0xRRGGBB literals.

use std::fs;
use std::path::Path;

const UI_CALLS: [&str; 12] = [
    ".c(", ".fill(", ".textc(", ".textc_bitmap(", ".textr(", ".line(", ".dashed(", ".slider(", ".toggle(",
    ".button(", ".icon(", ".swatch(",
];

/// True when `s` holds a 0xRRGGBB literal (exactly six hex digits).
fn has_hex6(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'0' && b[i + 1] == b'x' {
            let n = b[i + 2..].iter().take_while(|c| c.is_ascii_hexdigit() || **c == b'_').count();
            if n == 6 {
                return true;
            }
            i += 2 + n;
        } else {
            i += 1;
        }
    }
    false
}

/// 1-based line numbers of UI color calls that carry a hex literal.
fn violations(text: &str) -> Vec<usize> {
    let mut v = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        if UI_CALLS.iter().any(|c| code.contains(c)) && has_hex6(code) {
            v.push(i + 1);
        }
    }
    v
}

#[test]
fn scanner_flags_literals_only_in_ui_calls() {
    assert_eq!(violations("ui.fill(0.0, 0.0, 1.0, 1.0, 0x303030, 1.0);"), vec![1]);
    assert_eq!(violations("a\nself.button(1.0, 2.0, 3.0, 4.0, \"x\", 0xffcc33, None, 0, 9.0, a);"), vec![2]);
    assert!(violations("self.fill(0.0, 0.0, 1.0, 1.0, theme::PANEL_BG, 1.0);").is_empty());
    assert!(violations("let m = 0xFFFFFE;").is_empty());
    assert!(violations("self.fill(1.0, 1.0, 1.0, 1.0, theme::X, 1.0); // was 0x303030").is_empty());
    assert!(violations("self.line(0.0, 0.0, 1.0, 1.0, 1.0, 0x9E3779B97F4A7C15);").is_empty());
}

#[test]
fn no_hex_color_literals_in_ui_calls_outside_theme() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut bad = Vec::new();
    let mut n = 0;
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().and_then(|x| x.to_str()) != Some("rs") || p.file_name().unwrap() == "theme.rs" {
            continue;
        }
        n += 1;
        for l in violations(&fs::read_to_string(&p).unwrap()) {
            bad.push(format!("{}:{}", p.display(), l));
        }
    }
    assert!(n > 5, "src scan found too few files");
    assert!(bad.is_empty(), "hex color literal in UI call (use src/theme.rs): {:?}", bad);
}
