//! What a tile source can serve: its two dimensions, and the request that asks them.
//!
//! Pattern: Specification – `Area` and `Zoom` are dimensions of the scope of a source (`fs_delivery::Dimension`); the
//! value of a request for each is its own typed object, downcast once by its dimension, never a bare number or text.

mod area;
mod want;
mod zoom;

pub use area::{AreaDimension, AskedArea};
pub use want::tile_want;
pub use zoom::{AskedZoom, ZoomDimension};
