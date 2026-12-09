//! The tiles of an area.
//!
//! Pattern: Iterator – in TileID (Hilbert) order, the order a clustered PMTiles archive is written in.

mod curve;

use fs_geo::Bounds;

use self::curve::{Curve, Rect};
use crate::id::cell;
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
        TileCount(self.per_zoom().iter().map(|(_, n)| n.0).sum())
    }

    /// How many tiles per level.
    #[must_use]
    pub fn per_zoom(&self) -> Vec<(Zoom, TileCount)> {
        self.levels()
            .map(|zoom| {
                let rects = rects(&self.bounds, zoom);
                (zoom, TileCount(rects.iter().map(Rect::tiles).sum()))
            })
            .collect()
    }

    /// The tiles, level by level, each level along the Hilbert curve.
    pub fn tiles(&self) -> impl Iterator<Item = TileId> + use<> {
        let bounds = self.bounds;
        self.levels()
            .flat_map(move |zoom| Curve::new(zoom, rects(&bounds, zoom)))
    }

    /// Whether `id` is one of the tiles.
    #[must_use]
    pub fn contains(&self, id: TileId) -> bool {
        (self.zooms.min..=self.zooms.max).contains(&id.zoom)
            && rects(&self.bounds, id.zoom)
                .iter()
                .any(|r| (r.x.0..=r.x.1).contains(&id.x) && (r.y.0..=r.y.1).contains(&id.y))
    }

    /// Whether the box touches `other`.
    #[must_use]
    pub fn overlaps(&self, other: &Bounds) -> bool {
        self.bounds.parts().iter().any(|a| {
            other.parts().iter().any(|b| {
                a.west() <= b.east()
                    && a.east() >= b.west()
                    && a.south() <= b.north()
                    && a.north() >= b.south()
            })
        })
    }

    fn levels(&self) -> impl Iterator<Item = Zoom> + use<> {
        (self.zooms.min.0..=self.zooms.max.0).map(Zoom)
    }
}

/// The columns and rows of `bounds` at `zoom`, as rectangles that share no tile.
fn rects(bounds: &Bounds, zoom: Zoom) -> Vec<Rect> {
    let mut rects: Vec<Rect> = bounds
        .parts()
        .iter()
        .map(|part| {
            let (west, north) = cell(part.west().degrees(), part.north().degrees(), zoom);
            let (east, south) = cell(part.east().degrees(), part.south().degrees(), zoom);
            Rect {
                x: (west, east),
                y: (north, south),
            }
        })
        .collect();
    // The two parts of a box over the antimeridian may meet at a low zoom.
    if let [first, second] = rects[..]
        && second.x.1 >= first.x.0
    {
        rects = vec![Rect {
            x: (0, first.x.1.max(second.x.1)),
            y: first.y,
        }];
    }
    rects
}
