//! A box and zoom range of one tile source into one local PMTiles package.
//!
//! Pattern: Facade over Command + Observer – [`RegionDownload`] asks the terms of the source and the limits first,
//! then fetches tile by tile (one after another, polite to servers), writes them and tells a [`ProgressObserver`].
//!
//! Not here: installing the package, cutting packages for a repository.

#![deny(missing_docs)]

mod download;
mod estimate;
mod limits;
mod observer;
mod order;
mod plan;

pub use download::{RegionDownload, RegionReport};
pub use estimate::{Estimate, SampleSize};
pub use limits::RegionLimits;
pub use observer::{Carry, Progress, ProgressObserver};
pub use order::RegionOrder;
