//! Pure building blocks for sparse displacement storage (tile pool, eviction, resolution tiers, page entries).
//! No GPU access; not wired into rendering yet.
#![allow(dead_code)]

/// Free-list allocator over `capacity` tile slots.
pub(crate) struct TilePool {
    capacity: u32,
    next_fresh: u32,
    free_list: Vec<u32>,
    used: Vec<bool>,
}

impl TilePool {
    pub(crate) fn new(capacity: u32) -> Self {
        TilePool { capacity, next_fresh: 0, free_list: Vec::new(), used: vec![false; capacity as usize] }
    }

    /// Slot index, reusing freed slots first (most recently freed first); None when the pool is exhausted.
    pub(crate) fn alloc(&mut self) -> Option<u32> {
        let i = if let Some(i) = self.free_list.pop() {
            i
        } else if self.next_fresh < self.capacity {
            self.next_fresh += 1;
            self.next_fresh - 1
        } else {
            return None;
        };
        self.used[i as usize] = true;
        Some(i)
    }

    /// Returns false (and changes nothing) for out-of-range or not-allocated slots, so a double free is harmless.
    pub(crate) fn free(&mut self, i: u32) -> bool {
        match self.used.get_mut(i as usize) {
            Some(u) if *u => {
                *u = false;
                self.free_list.push(i);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn in_use(&self) -> u32 {
        self.used.iter().filter(|&&u| u).count() as u32
    }

    pub(crate) fn capacity(&self) -> u32 {
        self.capacity
    }

    pub(crate) fn reset(&mut self) {
        self.next_fresh = 0;
        self.free_list.clear();
        self.used.iter_mut().for_each(|u| *u = false);
    }
}

#[cfg(test)]
mod tile_pool_tests {
    use super::*;

    #[test]
    fn exhaustion_and_count() {
        let mut p = TilePool::new(3);
        assert_eq!((p.alloc(), p.alloc(), p.alloc()), (Some(0), Some(1), Some(2)));
        assert_eq!(p.alloc(), None);
        assert_eq!(p.in_use(), 3);
        assert_eq!(p.capacity(), 3);
    }

    #[test]
    fn reuse_after_free_without_duplicates() {
        let mut p = TilePool::new(4);
        let a: Vec<u32> = (0..4).map(|_| p.alloc().unwrap()).collect();
        assert!(p.free(a[1]) && p.free(a[3]));
        assert_eq!(p.in_use(), 2);
        let x = p.alloc().unwrap();
        let y = p.alloc().unwrap();
        assert_eq!((x, y), (3, 1));
        assert_eq!(p.alloc(), None);
        let mut all = vec![a[0], a[2], x, y];
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 4);
    }

    #[test]
    fn double_free_and_bad_index_are_ignored() {
        let mut p = TilePool::new(2);
        let i = p.alloc().unwrap();
        assert!(p.free(i));
        assert!(!p.free(i));
        assert!(!p.free(99));
        assert!(!p.free(1));
        assert_eq!(p.alloc(), Some(i));
    }

    #[test]
    fn reset_and_zero_capacity() {
        let mut p = TilePool::new(2);
        p.alloc();
        p.alloc();
        p.reset();
        assert_eq!((p.in_use(), p.alloc()), (0, Some(0)));
        assert_eq!(TilePool::new(0).alloc(), None);
    }
}
