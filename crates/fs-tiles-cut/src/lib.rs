//! Cutting vector features into vector tiles.
//!
//! Pattern: Builder – features in WGS-84 (geo types) go in once; one tile at a time comes out, clipped to the tile
//! with a margin and encoded as Mapbox vector tile bytes (the `mvt` crate stays behind this crate).
//!
//! Not here: reading a shapefile (a format package), writing the archive (`fs-tiles-pmtiles`), simplifying geometry
//! (a card: today a feature is cut as it is, so use a source that is already generalised for the zoom range).

#![deny(missing_docs)]

mod clip;
mod cutter;
mod project;
mod source;

pub use cutter::{CutLimits, Cutter};
pub use source::{LayerName, SourceFeature, SourceLayer};
