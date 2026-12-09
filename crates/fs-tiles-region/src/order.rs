//! What is wanted.
//!
//! Pattern: Value object – a name, an area with its zoom levels, and the credit to write.

use fs_delivery::Attribution;
use fs_tiles::{Coverage, RegionName};

/// Pattern: Value object – the order of a region.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionOrder {
    pub(crate) name: RegionName,
    pub(crate) coverage: Coverage,
    pub(crate) attribution: Option<Attribution>,
}

impl RegionOrder {
    /// The region `name` of `coverage`. The package carries the credit of the source.
    #[must_use]
    pub fn new(name: RegionName, coverage: Coverage) -> Self {
        Self {
            name,
            coverage,
            attribution: None,
        }
    }

    /// With this credit for a source without one; a credit of the source always wins.
    #[must_use]
    pub fn with_attribution(mut self, attribution: Attribution) -> Self {
        self.attribution = Some(attribution);
        self
    }
}
