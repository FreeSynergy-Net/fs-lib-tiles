//! Eviction and clearing of the cache.
//!
//! Pattern: Strategy (least recently used) – drops the entries unused the longest until the size limit holds;
//! `clear` drops everything the cache made, and nothing else in its directory.

use std::fs;

use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;

use super::disk::{io, path_of, shelves};
use super::index::Inner;
use super::private;
use super::versions::VERSIONS;
use super::{TileStore, lock};

impl TileStore {
    pub(super) fn evict(&self, inner: &mut Inner) {
        let max = self.limits().size().bytes();
        while inner.total > max {
            let Some(&key) = inner.order.values().next() else {
                break;
            };
            inner.remove(&key);
            self.discard(&path_of(self.place.dir(), key));
            inner.counters.evictions += 1;
        }
    }

    /// Removes every tile and version note.
    ///
    /// # Errors
    /// `cache-place`, `io`.
    pub fn clear(&self) -> Result<(), Coded<TileCode>> {
        let mut inner = lock(&self.inner);
        private::open_to_us(self.place.dir(), self.place.dir())?;
        for (_, path) in shelves(self.place.dir()).map_err(io)? {
            if path.is_dir() {
                fs::remove_dir_all(path).map_err(io)?;
            }
        }
        let notes = self.place.dir().join(VERSIONS);
        if notes.is_dir() {
            fs::remove_dir_all(notes).map_err(io)?;
        }
        lock(&self.versions).clear();
        inner.clear();
        Ok(())
    }
}
