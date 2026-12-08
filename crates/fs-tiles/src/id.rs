//! A tile of the Web-Mercator pyramid (XYZ scheme, y down, as in OSM and PMTiles).
//!
//! Pattern: Value object – a `z/x/y` that cannot be out of range once made.

use fs_types::GeoPoint;
use fs_types::coded::Coded;

use crate::{TileCode, Zoom};

/// Pattern: Value object – one tile z/x/y; x and y are indices below 2^z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileId {
    pub(crate) zoom: Zoom,
    pub(crate) x: u32,
    pub(crate) y: u32,
}

impl TileId {
    /// The tile in column `x` (west to east) and row `y` (north to south).
    ///
    /// # Errors
    /// `invalid-tile`: outside the pyramid.
    pub fn new(zoom: Zoom, x: u32, y: u32) -> Result<Self, Coded<TileCode>> {
        todo!("{zoom:?} {x} {y}")
    }

    /// The tile containing `point`; the latitude is clamped to the Web-Mercator range.
    #[must_use]
    pub fn containing(point: &GeoPoint, zoom: Zoom) -> Self {
        todo!("{point:?} {zoom:?}")
    }

    /// The zoom level.
    #[must_use]
    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// The column.
    #[must_use]
    pub fn x(&self) -> u32 {
        self.x
    }

    /// The row.
    #[must_use]
    pub fn y(&self) -> u32 {
        self.y
    }
}
