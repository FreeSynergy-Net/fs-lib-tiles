//! The tiles of an area.
//!
//! Pattern: Iterator – in TileID (Hilbert) order, the order a clustered PMTiles archive is written in.

use fs_geo::Bounds;

use crate::{TileCount, TileId, Zoom, ZoomRange};

/// Pattern: Iterator – the tiles of a box over a zoom range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coverage {
    bounds: Bounds,
    zooms: ZoomRange,
}

impl Coverage {
    /// The tiles of `bounds` over `zooms`; a box over the antimeridian is two parts inside.
    #[must_use]
    pub fn new(bounds: &Bounds, zooms: ZoomRange) -> Self {
        Self {
            bounds: *bounds,
            zooms,
        }
    }

    /// The box.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// The zoom levels.
    #[must_use]
    pub fn zooms(&self) -> ZoomRange {
        self.zooms
    }

    /// How many tiles in all.
    #[must_use]
    pub fn count(&self) -> TileCount {
        todo!()
    }

    /// How many tiles per level.
    #[must_use]
    pub fn per_zoom(&self) -> Vec<(Zoom, TileCount)> {
        todo!()
    }

    /// The tiles, level by level, each level along the Hilbert curve.
    pub fn tiles(&self) -> impl Iterator<Item = TileId> + use<> {
        std::iter::empty()
    }

    /// Whether the box touches `other`.
    #[must_use]
    pub fn overlaps(&self, other: &Bounds) -> bool {
        todo!("{other:?}")
    }
}
