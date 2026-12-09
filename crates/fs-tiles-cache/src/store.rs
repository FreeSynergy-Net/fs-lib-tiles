//! The tile cache proper: size-limited, least recently used out first, keep time, atomic writes.
//!
//! Pattern: Repository – tiles keyed by `(source, version, z/x/y)`; the index (`store/index.rs`) and the disk
//! layout (`store/disk.rs`) are collaborators.

mod disk;
mod index;
mod maintenance;
#[cfg(test)]
mod model;
mod shelf;
#[cfg(test)]
mod tests;
mod versions;

use std::collections::HashMap;
use std::fs;
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use fs_delivery::{CacheKey, DataVersion};
use fs_tiles::{ByteSize, TileCode, TileData, TileId, TileLimits};
use fs_types::coded::Coded;

use crate::{CacheLimits, CachePlace, CacheStats};
use disk::{HEADER, io, make_dirs, now_secs, path_of, read_tile, scan, touch, write_private};
use index::{Inner, Key};
pub(crate) use shelf::Shelf;

/// Pattern: Repository – a size-limited cache of tiles on disk, shared by the sources that are wrapped with it.
/// It keeps no tile larger than the shipped tile limit.
pub struct TileStore {
    place: CachePlace,
    limits: Mutex<CacheLimits>,
    inner: Mutex<Inner>,
    versions: Mutex<HashMap<CacheKey, DataVersion>>,
    tiles: TileLimits,
    tmp_counter: AtomicU64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn key(filed: Shelf, id: TileId) -> Key {
    (filed, id.zoom().level(), id.x(), id.y())
}

impl TileStore {
    /// Opens and scans the cache directory, made if needed. What is over the limit goes at once, oldest first.
    ///
    /// # Errors
    /// `io`.
    pub fn open(place: CachePlace, limits: CacheLimits) -> Result<Self, Coded<TileCode>> {
        make_dirs(place.dir()).map_err(io)?;
        let mut found = scan(place.dir()).map_err(io)?;
        found.sort_by_key(|f| f.used);
        let mut inner = Inner::default();
        for f in found {
            inner.add(f.key, f.size, f.stored_at);
        }
        let store = Self {
            place,
            limits: Mutex::new(limits),
            inner: Mutex::new(inner),
            versions: Mutex::new(HashMap::new()),
            tiles: TileLimits::default(),
            tmp_counter: AtomicU64::new(0),
        };
        store.evict(&mut lock(&store.inner));
        Ok(store)
    }

    /// Counters and sizes now.
    #[must_use]
    pub fn stats(&self) -> CacheStats {
        let inner = lock(&self.inner);
        CacheStats {
            entries: inner.map.len() as u64,
            size: ByteSize::new(inner.total),
            limit: self.limits().size(),
            counters: inner.counters,
        }
    }

    /// Changes the size limit; what is now too much goes at once.
    pub fn resize(&self, size: ByteSize) {
        {
            let mut limits = lock(&self.limits);
            *limits = limits.resized(size);
        }
        self.evict(&mut lock(&self.inner));
    }

    pub(crate) fn limits(&self) -> CacheLimits {
        *lock(&self.limits)
    }

    /// A tile no older than `keep`. A hit counts as use; an older tile is a miss, and kept.
    pub(crate) fn fresh(
        &self,
        filed: Shelf,
        id: TileId,
        keep: Option<Duration>,
    ) -> Option<TileData> {
        self.fresh_at(filed, id, keep, now_secs())
    }

    /// [`TileStore::fresh`] at the time `now`, in seconds.
    pub(crate) fn fresh_at(
        &self,
        filed: Shelf,
        id: TileId,
        keep: Option<Duration>,
        now: u64,
    ) -> Option<TileData> {
        let key = key(filed, id);
        let path = path_of(self.place.dir(), key);
        let mut inner = lock(&self.inner);
        let Some(entry) = inner.map.get(&key) else {
            inner.counters.misses += 1;
            return None;
        };
        if keep.is_some_and(|keep| now.saturating_sub(entry.stored_at) > keep.as_secs()) {
            // It stays until a fetch replaced it: the source may be away (`stale`).
            inner.counters.expired += 1;
            inner.counters.misses += 1;
            return None;
        }
        if let Some(tile) = read_tile(&path, &self.tiles) {
            inner.touch(key);
            inner.counters.hits += 1;
            drop(inner);
            touch(&path);
            Some(tile)
        } else {
            // The file vanished or is damaged: forget it.
            inner.remove(&key);
            let _ = fs::remove_file(&path);
            inner.counters.misses += 1;
            None
        }
    }

    /// Stores a tile and pushes out the least recently used ones until the limit holds. A tile over the tile limit,
    /// or alone over the size limit, is not stored (`false`).
    pub(crate) fn put(
        &self,
        filed: Shelf,
        id: TileId,
        tile: &TileData,
    ) -> Result<bool, Coded<TileCode>> {
        self.put_at(filed, id, tile, now_secs())
    }

    /// [`TileStore::put`] at the time `now`, in seconds.
    pub(crate) fn put_at(
        &self,
        filed: Shelf,
        id: TileId,
        tile: &TileData,
        now: u64,
    ) -> Result<bool, Coded<TileCode>> {
        let key = key(filed, id);
        let size = HEADER as u64 + tile.size().bytes();
        let max = self.limits().size().bytes();
        let path = path_of(self.place.dir(), key);
        let mut inner = lock(&self.inner);
        let replaced = inner.remove(&key).is_some();
        if size > max || tile.size() > self.tiles.tile_bytes() {
            if replaced {
                let _ = fs::remove_file(&path);
            }
            return Ok(false);
        }
        let stored = path.parent().map_or(Ok(()), make_dirs).and_then(|()| {
            write_private(
                &self.tmp_counter,
                &path,
                &[&now.to_le_bytes(), tile.as_bytes()],
            )
        });
        if let Err(e) = stored {
            let _ = fs::remove_file(&path);
            return Err(io(e));
        }
        inner.add(key, size, now);
        self.evict(&mut inner);
        Ok(true)
    }
}
