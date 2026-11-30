//! Stroke journal capture (toggle key U, default off). While a sculpt stroke runs, the pre-stroke words of every touched tile are
//! copied disp -> journal pool (a ring of `budget` bytes) before the brush pass of the same frame, so the saved bytes are always
//! pre-stroke. Only blocks not yet saved in this stroke are copied. The CPU marks blocks conservatively (the whole tile for every
//! patch the brush list touches; over-marking only costs journal bytes). Capture only: `UndoBook` still performs the real undo.
//! A stroke larger than the budget is dropped whole and flagged (never a partial undo). Pure logic, tests need no GPU.
use super::*;
use std::collections::HashMap;

/// Journal pool size in bytes (multiple of 4).
pub const JOURNAL_BUDGET: u64 = 128 << 20;

/// One buffer copy for the frame encoder: `bytes` from `src` (byte offset in `disp`) to `dst` (byte offset in the journal pool).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalCopy {
    pub src: u64,
    pub dst: u64,
    pub bytes: u64,
}

pub struct StrokeJournal {
    book: JournalBook,
    budget: u64,
    d: u32,
    saved: HashMap<u32, DirtyBlocks>,
    full: DirtyBlocks,
    active: bool,
    refused: bool,
    stroke_bytes: u64,
    pub last_bytes: u64,
    pub strokes: u64,
    pub refused_strokes: u64,
}

impl StrokeJournal {
    pub fn new(budget: u64, d: u32) -> Self {
        let mut full = DirtyBlocks::new(d);
        full.mark_rect(0, 0, d, d);
        Self {
            book: JournalBook::new(budget),
            budget,
            d,
            saved: HashMap::new(),
            full,
            active: false,
            refused: false,
            stroke_bytes: 0,
            last_bytes: 0,
            strokes: 0,
            refused_strokes: 0,
        }
    }

    pub fn in_stroke(&self) -> bool {
        self.active
    }

    /// Conservative capture of a whole tile (`tw` = bytes per tile). Appends the copies to `out`.
    pub fn touch_tile(&mut self, tile: u32, tw: u64, out: &mut Vec<JournalCopy>) {
        let now = self.full.clone();
        self.plan_tile(tile, &now, tw, out);
    }

    /// Copies for the blocks of `now` that are not saved yet in this stroke.
    pub fn plan_tile(&mut self, tile: u32, now: &DirtyBlocks, tw: u64, out: &mut Vec<JournalCopy>) {
        self.active = true;
        if self.refused {
            return;
        }
        let saved = self.saved.entry(tile).or_insert_with(|| DirtyBlocks::new(self.d));
        let mut fresh = DirtyBlocks::new(self.d);
        for i in 0..now.bits.len() {
            fresh.bits[i] = now.bits[i] && !saved.bits[i];
        }
        if fresh.count() == 0 {
            return;
        }
        let spans = dirty_word_spans(&fresh);
        let Some(mut off) = self.book.add(tile, spans.clone()) else {
            // Stroke exceeds the budget: drop it whole, record nothing more.
            self.book.end_stroke();
            let _ = self.book.undo();
            self.refused = true;
            self.stroke_bytes = 0;
            out.clear();
            return;
        };
        for (o, n) in spans {
            let mut src = tile as u64 * tw + o as u64 * 4;
            let mut left = n as u64 * 4;
            while left > 0 {
                let phys = off % self.budget;
                let take = left.min(self.budget - phys);
                out.push(JournalCopy { src, dst: phys, bytes: take });
                src += take;
                off += take;
                left -= take;
            }
            self.stroke_bytes += n as u64 * 4;
        }
        for i in 0..fresh.bits.len() {
            saved.bits[i] |= fresh.bits[i];
        }
    }

    pub fn end_stroke(&mut self) {
        if self.active {
            if self.refused {
                self.refused_strokes += 1;
            } else {
                self.book.end_stroke();
                self.strokes += 1;
                self.last_bytes = self.stroke_bytes;
            }
        }
        self.saved.clear();
        self.stroke_bytes = 0;
        self.active = false;
        self.refused = false;
    }

    /// HUD line, e.g. `journal U: off` or `journal 2.1 MB last stroke, 3 strokes`.
    pub fn hud(&self, on: bool) -> String {
        if !on {
            return "journal (U): off".to_string();
        }
        let cur = if self.refused { self.stroke_bytes } else { self.stroke_bytes.max(self.last_bytes) };
        let mut s = format!("journal: {:.2} MB stroke, {} strokes", cur as f64 / 1048576.0, self.strokes);
        if self.refused_strokes > 0 || self.refused {
            s.push_str(&format!(", {} over budget (not undoable)", self.refused_strokes + self.refused as u64));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(v: &[JournalCopy]) -> u64 {
        v.iter().map(|c| c.bytes).sum()
    }

    #[test]
    fn whole_tile_is_captured_once_per_stroke() {
        let tw = tile_bytes(256);
        let mut j = StrokeJournal::new(JOURNAL_BUDGET, 256);
        let mut out = Vec::new();
        j.touch_tile(3, tw, &mut out);
        assert_eq!(total(&out), tw);
        assert_eq!(out[0].src, 3 * tw);
        out.clear();
        j.touch_tile(3, tw, &mut out);
        assert!(out.is_empty(), "second frame of the same stroke saves nothing new");
        j.end_stroke();
        assert_eq!(j.last_bytes, tw);
        j.touch_tile(3, tw, &mut out);
        assert_eq!(total(&out), tw, "a new stroke saves the tile again");
    }

    #[test]
    fn later_frames_add_only_new_blocks() {
        let tw = tile_bytes(256);
        let mut j = StrokeJournal::new(JOURNAL_BUDGET, 256);
        let mut a = DirtyBlocks::new(256);
        a.mark_rect(0, 0, 15, 15);
        let mut out = Vec::new();
        j.plan_tile(0, &a, tw, &mut out);
        let first = total(&out);
        let mut b = a.clone();
        b.mark_rect(16, 0, 31, 15);
        out.clear();
        j.plan_tile(0, &b, tw, &mut out);
        let second = total(&out);
        assert!(first > 0 && second > 0 && first + second < tw);
        let mut c = DirtyBlocks::new(256);
        c.mark_rect(0, 0, 31, 15);
        let mut both = StrokeJournal::new(JOURNAL_BUDGET, 256);
        let mut o2 = Vec::new();
        both.plan_tile(0, &c, tw, &mut o2);
        // Adjacent blocks can share a boundary word, so separate frames may save a few words twice, never fewer.
        assert!(first + second >= total(&o2) && first + second <= total(&o2) + 16 * 4);
    }

    #[test]
    fn ring_wraps_and_never_overlaps_live_data() {
        let tw = tile_bytes(256);
        let budget = tw * 2 + 4096; // 4-byte multiple, not a tile multiple
        let mut j = StrokeJournal::new(budget, 256);
        let mut out = Vec::new();
        j.touch_tile(0, tw, &mut out);
        j.touch_tile(1, tw, &mut out);
        assert_eq!(total(&out), tw * 2);
        j.end_stroke();
        out.clear();
        j.touch_tile(2, tw, &mut out);
        assert_eq!(total(&out), tw);
        assert!(out.len() >= 2, "second stroke wraps the ring: {out:?}");
        assert!(out.iter().all(|c| c.dst + c.bytes <= budget && c.bytes % 4 == 0 && c.dst % 4 == 0));
    }

    #[test]
    fn stroke_over_budget_is_dropped_whole() {
        let tw = tile_bytes(256);
        let mut j = StrokeJournal::new(tw * 2, 256);
        let mut out = Vec::new();
        j.touch_tile(0, tw, &mut out);
        j.touch_tile(1, tw, &mut out);
        j.touch_tile(2, tw, &mut out);
        assert!(out.is_empty(), "no partial journal for a refused stroke");
        assert!(j.hud(true).contains("over budget"));
        j.end_stroke();
        assert_eq!(j.strokes, 0);
        assert_eq!(j.refused_strokes, 1);
        j.touch_tile(0, tw, &mut out);
        assert_eq!(total(&out), tw, "next stroke records again");
    }

    #[test]
    fn hud_off_and_on() {
        let mut j = StrokeJournal::new(JOURNAL_BUDGET, 256);
        assert_eq!(j.hud(false), "journal (U): off");
        let mut out = Vec::new();
        j.touch_tile(0, tile_bytes(256), &mut out);
        j.end_stroke();
        assert!(j.hud(true).starts_with("journal: 0.13 MB"));
    }
}
