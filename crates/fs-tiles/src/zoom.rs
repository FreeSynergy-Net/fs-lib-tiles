//! Zoom levels.
//!
//! Pattern: Value object – checked once against the active limits.

use fs_kernel_types::coded::Coded;

use crate::{TileCode, TileLimits};

/// Pattern: Value object – a zoom level, checked against the active [`TileLimits`] (ceiling 31: PMTiles v3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Zoom(pub(crate) u8);

impl Zoom {
    /// The level `level`.
    ///
    /// # Errors
    /// `invalid-zoom`: above the limit.
    pub fn new(level: u8, limits: &TileLimits) -> Result<Self, Coded<TileCode>> {
        if level > limits.max_zoom().0 {
            return Err(Coded::new(TileCode::InvalidZoom));
        }
        Ok(Self(level))
    }

    /// The number.
    #[must_use]
    pub fn level(self) -> u8 {
        self.0
    }
}

/// Pattern: Value object – the zoom levels from a lowest to a highest one, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ZoomRange {
    pub(crate) min: Zoom,
    pub(crate) max: Zoom,
}

impl ZoomRange {
    /// From `min` to `max`.
    ///
    /// # Errors
    /// `invalid-zoom`: `min` above `max`.
    pub fn new(min: Zoom, max: Zoom) -> Result<Self, Coded<TileCode>> {
        if min > max {
            return Err(Coded::new(TileCode::InvalidZoom));
        }
        Ok(Self { min, max })
    }

    /// The lowest level.
    #[must_use]
    pub fn min(&self) -> Zoom {
        self.min
    }

    /// The highest level.
    #[must_use]
    pub fn max(&self) -> Zoom {
        self.max
    }
}
