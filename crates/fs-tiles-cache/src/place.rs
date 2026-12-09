//! Where a cache lives.
//!
//! Pattern: Value object – an absolute directory, so it never depends on where a program was started.

use std::path::{Path, PathBuf};

use fs_tiles::TileCode;
use fs_types::coded::Coded;

/// Pattern: Value object – the directory of a cache; made for this user alone when the store opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachePlace(PathBuf);

impl CachePlace {
    /// The directory `dir`.
    ///
    /// # Errors
    /// `policy`: a relative path.
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self, Coded<TileCode>> {
        let dir = dir.into();
        if !dir.is_absolute() {
            return Err(Coded::new(TileCode::Policy).with_text("limit", "cache-place"));
        }
        Ok(Self(dir))
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.0
    }
}
