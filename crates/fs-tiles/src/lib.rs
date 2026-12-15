//! The tile standard without I/O: tile ids and coverage in Web-Mercator, the interface of a tile source, the
//! chain of sources and the limits of tile work.
//!
//! Pattern: Strategy – [`TileSource`] is where tiles come from; [`TileChain`] (Chain of Responsibility) and
//! [`NoTiles`] (Null Object) are sources too.
//!
//! Not here: archives, network, disk, decoding of vector tiles, drawing.

#![deny(missing_docs)]

mod chain;
mod code;
mod coverage;
mod data;
mod id;
#[cfg(feature = "conformance")]
pub mod kit;
mod limits;
mod memory;
mod name;
mod none;
mod record;
mod scope;
mod size;
mod source;
mod source_name;
mod zoom;

pub use chain::TileChain;
pub use code::TileCode;
pub use coverage::Coverage;
pub use data::{SourceInfo, TileData};
/// The version of the data behind a source: the one of the shared base.
pub use fs_delivery::DataVersion;
pub use id::TileId;
pub use limits::{TileLimitValues, TileLimits};
pub use memory::MemoryTiles;
pub use name::RegionName;
pub use none::NoTiles;
pub use record::{
    ChainProfile, Crs, KindName, MapChainSubject, MatrixSet, OpenEnv, ReaderKind, Readers,
    TileKind, TileLink, TileMatrix, TileSourceRecord,
};
pub use scope::{AreaDimension, AskedArea, AskedZoom, ZoomDimension, tile_want};
pub use size::{ByteSize, TileCount};
pub use source::TileSource;
pub use source_name::SourceName;
pub use zoom::{Zoom, ZoomRange};
