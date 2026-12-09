//! In-memory index of the cache, in the order of use.
//!
//! Pattern: Repository (internal) – keeps key -> entry and the order of use consistent; the files are managed by
//! `disk.rs`.

use std::collections::{BTreeMap, HashMap};

use super::shelf::Shelf;
use crate::stats::Counters;

/// `(shelf, z, x, y)`.
pub(super) type Key = (Shelf, u8, u32, u32);

pub(super) struct Entry {
    pub(super) size: u64,
    pub(super) tick: u64,
    pub(super) stored_at: u64,
}

#[derive(Default)]
pub(super) struct Inner {
    pub(super) map: HashMap<Key, Entry>,
    pub(super) order: BTreeMap<u64, Key>,
    pub(super) total: u64,
    tick: u64,
    pub(super) counters: Counters,
}

impl Inner {
    /// Adds an entry as the most recently used one. The key must not be there.
    pub(super) fn add(&mut self, key: Key, size: u64, stored_at: u64) {
        self.tick += 1;
        let tick = self.tick;
        self.total += size;
        self.order.insert(tick, key);
        self.map.insert(
            key,
            Entry {
                size,
                tick,
                stored_at,
            },
        );
    }

    pub(super) fn remove(&mut self, key: &Key) -> Option<Entry> {
        let entry = self.map.remove(key)?;
        self.order.remove(&entry.tick);
        self.total -= entry.size;
        Some(entry)
    }

    /// Marks `key` as the most recently used one.
    pub(super) fn touch(&mut self, key: Key) {
        if let Some(entry) = self.map.get_mut(&key) {
            self.order.remove(&entry.tick);
            self.tick += 1;
            entry.tick = self.tick;
            self.order.insert(self.tick, key);
        }
    }

    pub(super) fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
        self.total = 0;
    }
}
