//! Where a cache lives.
//!
//! Pattern: Value object – an absolute directory, so it never depends on where a program was started.

use std::path::{Component, Path, PathBuf};

use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;

/// Pattern: Value object – the directory of a cache; made for this user alone when the store opens, and refused
/// when it exists and others can reach it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachePlace(PathBuf);

impl CachePlace {
    /// The directory `dir`.
    ///
    /// # Errors
    /// `cache-place`: a relative path, or one with `..`.
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self, Coded<TileCode>> {
        let dir = dir.into();
        if !dir.is_absolute() || dir.components().any(|c| c == Component::ParentDir) {
            return Err(Coded::new(TileCode::CachePlace));
        }
        // Without a trailing slash, which would walk through a link before it is looked at.
        Ok(Self(dir.components().collect()))
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.0
    }
}
