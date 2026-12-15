//! The zoom dimension of a tile source.
//!
//! Pattern: Specification – covers a request when the asked zoom level is inside the range of the source.

use fs_delivery::{Covered, Dimension, DimensionName, Facet, FacetValue, ScopeReason};

use crate::{Zoom, ZoomRange};

/// Pattern: Value object – the value of a request for the dimension `zoom`: the level that is wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskedZoom(pub Zoom);

impl FacetValue for AskedZoom {}

impl AskedZoom {
    /// The facet of a request for `zoom`.
    #[must_use]
    pub fn facet(zoom: Zoom) -> Facet {
        Facet::new(ZoomDimension::name_of_dimension(), Box::new(Self(zoom)))
    }
}

/// Pattern: Specification – the dimension `zoom`: the levels a source has tiles at.
#[derive(Clone, Copy, Debug)]
pub struct ZoomDimension {
    zooms: ZoomRange,
}

impl ZoomDimension {
    /// The levels `zooms`.
    #[must_use]
    pub fn new(zooms: ZoomRange) -> Self {
        Self { zooms }
    }

    /// The registry key of the dimension.
    #[must_use]
    pub fn name_of_dimension() -> DimensionName {
        DimensionName::parse("zoom").unwrap_or_else(|_| unreachable!("`zoom` is a checked word"))
    }
}

impl Dimension for ZoomDimension {
    fn name(&self) -> DimensionName {
        Self::name_of_dimension()
    }

    fn covers(&self, asked: &Facet) -> Covered {
        // One downcast; a value of another type is not covered (fail closed).
        let reason = match asked.downcast::<AskedZoom>() {
            Some(AskedZoom(level)) if (self.zooms.min()..=self.zooms.max()).contains(level) => {
                return Covered::Yes;
            }
            Some(_) => "zoom-out-of-range",
            None => "unreadable-zoom",
        };
        Covered::No(
            ScopeReason::parse(reason).unwrap_or_else(|_| unreachable!("a constant checked word")),
        )
    }
}
