//! What a source hands out.
//!
//! Pattern: Value object – a tile that exists is within the limits.

use std::fmt;

use bytes::Bytes;
use fs_geo::Bounds;
use fs_types::coded::Coded;

use crate::{ByteSize, TileCode, TileLimits, ZoomRange};

/// Pattern: Value object – one uncompressed MVT tile, never larger than the limits it was made under.
#[derive(Clone, PartialEq, Eq)]
pub struct TileData(Bytes);

impl TileData {
    /// The tile `bytes`, as a source makes it.
    ///
    /// # Errors
    /// `too-large`: more than `limits` allow.
    pub fn within(bytes: impl Into<Vec<u8>>, limits: &TileLimits) -> Result<Self, Coded<TileCode>> {
        let bytes = bytes.into();
        if bytes.len() as u64 > limits.tile_bytes().bytes() {
            return Err(Coded::new(TileCode::TooLarge));
        }
        Ok(Self(bytes.into()))
    }

    /// The bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// How many bytes.
    #[must_use]
    pub fn size(&self) -> ByteSize {
        ByteSize::new(self.0.len() as u64)
    }
}

impl fmt::Debug for TileData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TileData({} bytes)", self.0.len())
    }
}

/// Pattern: Value object – what a source knows about itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourceInfo {
    zooms: ZoomRange,
    bounds: Option<Bounds>,
}

impl SourceInfo {
    /// A source with data for `zooms`, inside `bounds` when known.
    #[must_use]
    pub fn new(zooms: ZoomRange, bounds: Option<Bounds>) -> Self {
        Self { zooms, bounds }
    }

    /// The levels with data.
    #[must_use]
    pub fn zooms(&self) -> ZoomRange {
        self.zooms
    }

    /// The area with data, when known.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }
}

/// Pattern: Value object – the version of the data behind a source (`ETag` or `Last-Modified`), opaque.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DataVersion(String);

impl DataVersion {
    /// The version `text`; `None` for an empty one or one with control characters.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let usable = !text.is_empty() && !text.chars().any(char::is_control);
        usable.then(|| Self(text.to_owned()))
    }
}

impl fmt::Display for DataVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
