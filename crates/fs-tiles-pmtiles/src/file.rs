//! A local archive file.
//!
//! Pattern: Adapter – the file backend of the `pmtiles` crate behind [`RangeRead`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{ByteRange, RangeAnswer, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;
use pmtiles::{AsyncBackend, FileBackend};

use crate::RangeRead;
use crate::failure::coded;

/// Pattern: Value object – the absolute path of a `.pmtiles` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchivePath(PathBuf);

impl ArchivePath {
    /// The path of an archive.
    ///
    /// # Errors
    /// `policy`: not absolute, or not named `.pmtiles`.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, Coded<TileCode>> {
        let path = path.into();
        let named = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("pmtiles"));
        if !path.is_absolute() || !named {
            return Err(Coded::new(TileCode::Policy));
        }
        Ok(Self(path))
    }

    /// The path.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// Pattern: Adapter – byte ranges of a local file (an offline region package, or any downloaded archive).
#[derive(Clone)]
pub struct FileRange {
    backend: Arc<FileBackend>,
    id: SourceId,
    terms: Terms,
}

impl FileRange {
    /// Opens the file.
    ///
    /// # Errors
    /// `io`: it cannot be opened. `policy`: its name cannot be a source id.
    pub async fn open(path: &ArchivePath, terms: Terms) -> Result<Self, Coded<TileCode>> {
        let id = SourceId::local(&format!("file:{}", path.0.display()))
            .map_err(|_| Coded::new(TileCode::Policy))?;
        let backend = FileBackend::try_from(path.as_path())
            .await
            .map_err(|_| Coded::new(TileCode::Io))?;
        Ok(Self {
            backend: Arc::new(backend),
            id,
            terms,
        })
    }
}

impl Sourced for FileRange {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl RangeRead for FileRange {
    async fn read(&self, range: ByteRange) -> Result<RangeAnswer, Coded<TileCode>> {
        let length =
            usize::try_from(range.length().get()).map_err(|_| Coded::new(TileCode::TooLarge))?;
        let response = self
            .backend
            .read(range.offset(), length)
            .await
            .map_err(|e| coded(&e))?;
        RangeAnswer::within(range, Vec::from(response.bytes), None)
            .map_err(|_| Coded::new(TileCode::TooLarge))
    }
}
