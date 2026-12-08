//! The limits of tile work.
//!
//! Pattern: Value object – read from the active profile, never above the ceilings.

use std::num::NonZeroUsize;

use fs_types::coded::Coded;

use crate::{ByteSize, TileCode, Zoom};

/// The limits as a profile writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileLimitValues {
    /// Largest tile, in bytes.
    pub tile_bytes: u64,
    /// Largest archive directory, decompressed, in bytes.
    pub directory_bytes: u64,
    /// Bytes the directory cache of one archive may hold.
    pub directory_budget: u64,
    /// Reads at the same time per archive.
    pub in_flight: u8,
    /// Highest zoom level.
    pub max_zoom: u8,
}

/// Pattern: Value object – the limits in force. The default is the shipped data (`catalog/settings.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileLimits {
    values: TileLimitValues,
}

impl TileLimits {
    /// The limits of a profile.
    ///
    /// # Errors
    /// `policy`: a value past its ceiling; the parameter `limit` names it.
    pub fn within_ceilings(values: TileLimitValues) -> Result<Self, Coded<TileCode>> {
        todo!("{values:?}")
    }

    /// Largest tile.
    #[must_use]
    pub fn tile_bytes(&self) -> ByteSize {
        ByteSize::new(self.values.tile_bytes)
    }

    /// Largest directory, decompressed.
    #[must_use]
    pub fn directory_bytes(&self) -> ByteSize {
        ByteSize::new(self.values.directory_bytes)
    }

    /// What the directory cache of one archive may hold.
    #[must_use]
    pub fn directory_budget(&self) -> ByteSize {
        ByteSize::new(self.values.directory_budget)
    }

    /// Reads at the same time per archive.
    #[must_use]
    pub fn in_flight(&self) -> NonZeroUsize {
        todo!()
    }

    /// Highest zoom level.
    #[must_use]
    pub fn max_zoom(&self) -> Zoom {
        Zoom(self.values.max_zoom)
    }
}

impl Default for TileLimits {
    fn default() -> Self {
        todo!()
    }
}
