//! The version of each source's data, and tiles kept past their time.
//!
//! Pattern: Repository (internal) – `versions/<key of the source>` holds the last version seen, so after a restart
//! while offline the cache still knows which of its tiles to answer with.

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use fs_delivery::{CacheKey, DataVersion};
use fs_tiles::{TileData, TileId};

use super::disk::{path_of, write_private};
use super::private;
use super::shelf::{Shelf, hex};
use super::{TileStore, key, lock};

pub(super) const VERSIONS: &str = "versions";

/// More than any version is long.
const NOTE_BYTES: u64 = 1024;

impl TileStore {
    fn note(&self, source: CacheKey) -> PathBuf {
        self.place.dir().join(VERSIONS).join(hex(source.as_bytes()))
    }

    /// Remembers what version the data of `source` has now.
    pub(crate) fn remember_version(&self, source: CacheKey, version: &DataVersion) {
        let mut known = lock(&self.versions);
        if known.get(&source) == Some(version) {
            return;
        }
        known.insert(source, version.clone());
        if private::make(self.place.dir(), &self.place.dir().join(VERSIONS)).is_ok() {
            // Without the note only an offline restart loses its tiles.
            let _ = write_private(
                &self.tmp_counter,
                &self.note(source),
                &[version.as_wire().as_bytes()],
            );
        }
    }

    /// The last version of `source` seen, also before this start.
    pub(crate) fn known_version(&self, source: CacheKey) -> Option<DataVersion> {
        let mut known = lock(&self.versions);
        if let Some(version) = known.get(&source) {
            return Some(version.clone());
        }
        let notes = self.place.dir().join(VERSIONS);
        if private::open_to_us(self.place.dir(), &notes) != Ok(true) {
            return None;
        }
        let mut text = String::new();
        fs::File::open(self.note(source))
            .ok()?
            .take(NOTE_BYTES)
            .read_to_string(&mut text)
            .ok()?;
        let version = DataVersion::parse(&text).ok()?;
        known.insert(source, version.clone());
        Some(version)
    }

    /// A tile regardless of its age, for when its source is away.
    pub(crate) fn stale(&self, filed: Shelf, id: TileId) -> Option<TileData> {
        let key = key(filed, id);
        let path = path_of(self.place.dir(), key);
        let mut inner = lock(&self.inner);
        inner.map.get(&key)?;
        let tile = self.kept(&path);
        if tile.is_none() {
            inner.remove(&key);
            self.discard(&path);
        }
        tile
    }

    /// The source no longer has this tile.
    pub(crate) fn forget(&self, filed: Shelf, id: TileId) {
        let key = key(filed, id);
        let mut inner = lock(&self.inner);
        if inner.remove(&key).is_some() {
            self.discard(&path_of(self.place.dir(), key));
        }
    }
}
