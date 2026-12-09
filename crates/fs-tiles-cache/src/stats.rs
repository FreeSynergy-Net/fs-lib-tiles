//! Cache statistics snapshot.
//!
//! Pattern: Value object – a plain copyable snapshot, produced by `TileStore::stats`.

use fs_tiles::ByteSize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counters {
    pub(crate) hits: u64,
    pub(crate) misses: u64,
    pub(crate) evictions: u64,
    pub(crate) expired: u64,
}

/// Pattern: Value object – counters and sizes of a cache at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheStats {
    pub(crate) entries: u64,
    pub(crate) size: ByteSize,
    pub(crate) limit: ByteSize,
    pub(crate) counters: Counters,
}

impl CacheStats {
    /// How many tiles are stored.
    #[must_use]
    pub fn entries(&self) -> u64 {
        self.entries
    }

    /// What they take on disk, entry headers included.
    #[must_use]
    pub fn size(&self) -> ByteSize {
        self.size
    }

    /// The limit in force.
    #[must_use]
    pub fn limit(&self) -> ByteSize {
        self.limit
    }

    /// Lookups answered from the cache.
    #[must_use]
    pub fn hits(&self) -> u64 {
        self.counters.hits
    }

    /// Lookups not answered.
    #[must_use]
    pub fn misses(&self) -> u64 {
        self.counters.misses
    }

    /// Entries removed to keep the limit.
    #[must_use]
    pub fn evictions(&self) -> u64 {
        self.counters.evictions
    }

    /// Lookups that found a tile past its keep time.
    #[must_use]
    pub fn expired(&self) -> u64 {
        self.counters.expired
    }
}
