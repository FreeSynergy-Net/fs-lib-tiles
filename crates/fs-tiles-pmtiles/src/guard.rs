//! What the `pmtiles` reader may read.
//!
//! Pattern: Decorator over `AsyncBackend` — refuses a read larger than a tile may be, before it
//! happens, and tries every directory with a limit before the reader decompresses it without one.
//! The reader keeps the layout of the archive to itself, so it is read here from the fixed v3 header.
//! A read of another version is refused here, first of all. The limits are `TileLimits`.

use std::sync::{Arc, OnceLock};

use bytes::Bytes;
use fs_kernel_types::coded::Coded;
use fs_tiles::{TileCode, TileLimits};
use pmtiles::{AsyncBackend, BackendResponse, Compression, PmtError, PmtResult};

use crate::decode::bounded;
use crate::failure::carried;

/// The header of PMTiles v3, and the opening read of the reader: header and root directory fit into it.
const HEADER_BYTES: usize = 127;
const OPENING_BYTES: usize = 16 * 1024;

/// A size of the limits as memory counts it.
pub(crate) fn memory(size: fs_tiles::ByteSize) -> usize {
    usize::try_from(size.bytes()).unwrap_or(usize::MAX)
}

fn word(header: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(header.get(at..at + 8)?.try_into().ok()?))
}

#[derive(Clone, Copy)]
struct Layout {
    root: (u64, u64),
    leaves: (u64, u64),
    internal: Compression,
}

impl Layout {
    fn read(header: &[u8]) -> Option<Self> {
        if header.len() < HEADER_BYTES {
            return None;
        }
        Some(Self {
            root: (word(header, 8)?, word(header, 16)?),
            leaves: (word(header, 40)?, word(header, 48)?),
            internal: Compression::try_from(*header.get(97)?).ok()?,
        })
    }

    fn is_leaf(&self, offset: u64) -> bool {
        offset >= self.leaves.0 && offset - self.leaves.0 < self.leaves.1
    }
}

/// What the first read told about the archive.
#[derive(Default)]
pub(crate) struct Facts {
    layout: OnceLock<Layout>,
    version: OnceLock<String>,
}

impl Facts {
    /// `ETag` or `Last-Modified` of the first read, if the backend has one.
    pub(crate) fn version(&self) -> Option<&str> {
        self.version.get().map(String::as_str)
    }
}

/// The backend `B` behind the limits.
pub(crate) struct Guarded<B> {
    pub(crate) inner: B,
    pub(crate) facts: Arc<Facts>,
    pub(crate) limits: TileLimits,
}

impl<B: AsyncBackend + Sync + Send> Guarded<B> {
    /// No read is larger than the largest thing it may be for.
    fn largest_read(&self) -> usize {
        memory(self.limits.tile_bytes())
            .max(memory(self.limits.directory_bytes()))
            .max(OPENING_BYTES)
    }

    async fn check_directory(&self, compression: Compression, raw: Bytes) -> PmtResult<()> {
        // What cannot be read here the reader refuses itself, with its own words.
        if matches!(compression, Compression::Zstd | Compression::Unknown) {
            return Ok(());
        }
        let limit = memory(self.limits.directory_bytes());
        match bounded(compression, raw, limit).await? {
            Some(_) => Ok(()),
            None => Err(carried(
                Coded::new(TileCode::TooLarge).with_text("what", "directory"),
            )),
        }
    }

    async fn first_read(&self, response: &BackendResponse) -> PmtResult<()> {
        if let Some(version) = &response.data_version_string {
            let _ = self.facts.version.set(version.clone());
        }
        let Some(layout) = Layout::read(&response.bytes) else {
            return Ok(()); // the reader says what is wrong with it
        };
        let _ = self.facts.layout.set(layout);
        let start = usize::try_from(layout.root.0).ok();
        let end = start.zip(usize::try_from(layout.root.1).ok());
        let end = end.and_then(|(s, l)| s.checked_add(l));
        if let (Some(start), Some(end)) = (start, end)
            && start <= end
            && end <= response.bytes.len()
        {
            self.check_directory(layout.internal, response.bytes.slice(start..end))
                .await?;
        }
        Ok(())
    }
}

impl<B: AsyncBackend + Sync + Send> AsyncBackend for Guarded<B> {
    async fn read(&self, offset: u64, length: usize) -> PmtResult<BackendResponse> {
        if length > self.largest_read() {
            return Err(carried(Coded::new(TileCode::TooLarge)));
        }
        let response = self.inner.read(offset, length).await?;
        // Bytes of another version are not the bytes this directory points at: say so before
        // anything tries to read them, or the failure looks like a broken archive.
        if let (Some(first), Some(now)) = (self.facts.version.get(), &response.data_version_string)
            && first != now
        {
            return Err(PmtError::SourceModified);
        }
        // Only the very first read is the header's: a leaf section may begin at 0 too, and a server
        // need not answer a later range with what it sent the first time.
        if offset == 0 && self.facts.layout.get().is_none() {
            self.first_read(&response).await?;
        } else if let Some(layout) = self.facts.layout.get()
            && layout.is_leaf(offset)
        {
            self.check_directory(layout.internal, response.bytes.clone())
                .await?;
        }
        Ok(response)
    }
}
