//! The area dimension of a tile source.
//!
//! Pattern: Specification – covers a request when the asked tile lies in (touches) the area of the source.

use fs_delivery::{Covered, Dimension, DimensionName, Facet, FacetValue, ScopeReason};
use fs_geo::Bounds;

use crate::{Coverage, TileId, ZoomRange};

/// Pattern: Value object – the value of a request for the dimension `area`: the tile that is wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskedArea(pub TileId);

impl FacetValue for AskedArea {}

impl AskedArea {
    /// The facet of a request for `tile`.
    #[must_use]
    pub fn facet(tile: TileId) -> Facet {
        Facet::new(AreaDimension::name_of_dimension(), Box::new(Self(tile)))
    }
}

/// Pattern: Specification – the dimension `area`: the box a source has tiles in.
#[derive(Clone, Copy, Debug)]
pub struct AreaDimension {
    bounds: Bounds,
}

impl AreaDimension {
    /// The area `bounds`.
    #[must_use]
    pub fn new(bounds: Bounds) -> Self {
        Self { bounds }
    }

    /// The registry key of the dimension.
    #[must_use]
    pub fn name_of_dimension() -> DimensionName {
        DimensionName::parse("area").unwrap_or_else(|_| unreachable!("`area` is a checked word"))
    }
}

impl Dimension for AreaDimension {
    fn name(&self) -> DimensionName {
        Self::name_of_dimension()
    }

    fn covers(&self, asked: &Facet) -> Covered {
        // One downcast; a value of another type is not covered (fail closed).
        match asked.downcast::<AskedArea>() {
            Some(AskedArea(tile)) => {
                let level = ZoomRange::new(tile.zoom(), tile.zoom());
                let inside =
                    level.is_ok_and(|zooms| Coverage::new(&self.bounds, zooms).contains(*tile));
                if inside {
                    Covered::Yes
                } else {
                    no("outside-area")
                }
            }
            None => no("unreadable-area"),
        }
    }
}

fn no(reason: &str) -> Covered {
    Covered::No(
        ScopeReason::parse(reason).unwrap_or_else(|_| unreachable!("a constant checked word")),
    )
}
