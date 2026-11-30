//! Pick readback ring: N slots so a pick readback never blocks the frame (pure logic, no GPU).
//! Flow per slot: `next_slot` (Idle -> Copying) -> copy encoded -> `on_submitted` (Copying -> Mapping,
//! `map_async` issued) -> map callback -> `on_mapped` (Mapping -> Ready) -> `take_ready` (Ready -> Idle).

pub(crate) const RING: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Idle,
    Copying,
    Mapping(u64),
    Ready(u64),
}

/// Result of `take_ready`: unmap `slot` now (it is Idle again) and read it unless `stale` (an even newer result was
/// already taken); unmap every `dropped` slot without reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Taken {
    pub slot: usize,
    pub seq: u64,
    pub stale: bool,
    pub dropped: [Option<usize>; RING],
}

#[derive(Debug)]
pub(crate) struct PickRing {
    slots: [Slot; RING],
    seq: u64,
    last_taken: u64,
}

impl PickRing {
    pub fn new() -> Self {
        Self { slots: [Slot::Idle; RING], seq: 0, last_taken: 0 }
    }

    pub fn state(&self, slot: usize) -> Slot {
        self.slots[slot]
    }

    /// Reserve an idle slot for a new copy. `None` when every slot is in flight (skip this frame's pick).
    pub fn next_slot(&mut self) -> Option<usize> {
        let i = self.slots.iter().position(|s| *s == Slot::Idle)?;
        self.slots[i] = Slot::Copying;
        Some(i)
    }

    /// The copy into `slot` was submitted and `map_async` requested. Returns its sequence number.
    pub fn on_submitted(&mut self, slot: usize) -> Option<u64> {
        if self.slots[slot] != Slot::Copying {
            return None;
        }
        self.seq += 1;
        self.slots[slot] = Slot::Mapping(self.seq);
        Some(self.seq)
    }

    /// The map callback fired for `slot`. Returns false if the slot was not mapping.
    pub fn on_mapped(&mut self, slot: usize) -> bool {
        if let Slot::Mapping(q) = self.slots[slot] {
            self.slots[slot] = Slot::Ready(q);
            true
        } else {
            false
        }
    }

    /// Newest ready result wins; older ready slots are dropped. All of them return to Idle.
    pub fn take_ready(&mut self) -> Option<Taken> {
        let mut best: Option<(usize, u64)> = None;
        for (i, s) in self.slots.iter().enumerate() {
            if let Slot::Ready(q) = *s {
                if best.map_or(true, |(_, bq)| q > bq) {
                    best = Some((i, q));
                }
            }
        }
        let (slot, seq) = best?;
        let mut dropped = [None; RING];
        for (i, s) in self.slots.iter_mut().enumerate() {
            if i != slot && matches!(*s, Slot::Ready(_)) {
                dropped[i] = Some(i);
                *s = Slot::Idle;
            }
        }
        self.slots[slot] = Slot::Idle;
        let stale = seq < self.last_taken;
        self.last_taken = self.last_taken.max(seq);
        Some(Taken { slot, seq, stale, dropped })
    }

    /// Slots currently not Idle.
    pub fn in_flight(&self) -> usize {
        self.slots.iter().filter(|s| **s != Slot::Idle).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_hands_out_busy_slot_and_exhausts() {
        let mut r = PickRing::new();
        let a = r.next_slot().unwrap();
        let b = r.next_slot().unwrap();
        let c = r.next_slot().unwrap();
        assert!(a != b && b != c && a != c);
        assert_eq!(r.next_slot(), None);
        r.on_submitted(a);
        assert_eq!(r.next_slot(), None);
        assert!(r.on_mapped(a));
        assert_eq!(r.next_slot(), None);
        r.take_ready().unwrap();
        assert_eq!(r.next_slot(), Some(a));
    }

    #[test]
    fn newest_wins_and_older_dropped() {
        let mut r = PickRing::new();
        let a = r.next_slot().unwrap();
        r.on_submitted(a);
        let b = r.next_slot().unwrap();
        r.on_submitted(b);
        r.on_mapped(b);
        r.on_mapped(a);
        let t = r.take_ready().unwrap();
        assert_eq!(t.slot, b);
        assert_eq!(t.dropped.iter().flatten().copied().collect::<Vec<_>>(), vec![a]);
        assert_eq!(r.in_flight(), 0);
        assert_eq!(r.take_ready(), None);
    }

    #[test]
    fn late_older_result_is_stale() {
        let mut r = PickRing::new();
        let a = r.next_slot().unwrap();
        r.on_submitted(a);
        let b = r.next_slot().unwrap();
        r.on_submitted(b);
        r.on_mapped(b);
        assert!(!r.take_ready().unwrap().stale);
        r.on_mapped(a);
        let t = r.take_ready().unwrap();
        assert!(t.stale && t.slot == a);
    }

    #[test]
    fn mapping_slot_not_taken_and_bad_transitions_rejected() {
        let mut r = PickRing::new();
        let a = r.next_slot().unwrap();
        assert_eq!(r.on_submitted(a), Some(1));
        assert_eq!(r.take_ready(), None);
        assert_eq!(r.on_submitted(a), None);
        assert!(!r.on_mapped(2));
        assert_eq!(r.state(a), Slot::Mapping(1));
    }

    #[test]
    fn no_leaks_over_random_sequences() {
        let mut x: u64 = 0x9E3779B97F4A7C15;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut r = PickRing::new();
        let mut last_taken = 0u64;
        for _ in 0..1000 {
            match next() % 4 {
                0 => {
                    let before = r.in_flight();
                    if let Some(i) = r.next_slot() {
                        assert_eq!(r.state(i), Slot::Copying);
                        assert_eq!(r.in_flight(), before + 1);
                    } else {
                        assert_eq!(before, RING);
                    }
                }
                1 => {
                    let i = (next() % RING as u64) as usize;
                    if r.state(i) == Slot::Copying {
                        assert!(r.on_submitted(i).is_some());
                    }
                }
                2 => {
                    let i = (next() % RING as u64) as usize;
                    let was = matches!(r.state(i), Slot::Mapping(_));
                    assert_eq!(r.on_mapped(i), was);
                }
                _ => {
                    if let Some(t) = r.take_ready() {
                        assert_eq!(t.stale, t.seq < last_taken);
                        last_taken = last_taken.max(t.seq);
                    }
                }
            }
        }
        for i in 0..RING {
            if r.state(i) == Slot::Copying {
                r.on_submitted(i);
            }
            r.on_mapped(i);
        }
        r.take_ready();
        assert_eq!(r.in_flight(), 0);
    }
}
