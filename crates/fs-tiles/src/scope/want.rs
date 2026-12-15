//! The request a chain of tile sources is asked with.
//!
//! Pattern: Builder – one tile becomes a `Want` of kind `tile` with its two facets.

use fs_delivery::{Reach, SourceKindName, Use, Want};

use super::{AskedArea, AskedZoom};
use crate::TileId;

/// The request for the tile `id`, to be used as `usage`, by sources reached no farther than `reach_cap`: kind `tile`,
/// the facets `area` and `zoom`.
///
/// # Panics
/// Never: `tile` is a checked word.
#[must_use]
pub fn tile_want(id: TileId, usage: Use, reach_cap: Reach) -> Want {
    let kind = SourceKindName::parse("tile").unwrap_or_else(|_| unreachable!("`tile` is a word"));
    Want::new(kind, usage, reach_cap)
        .with(AskedArea::facet(id))
        .with(AskedZoom::facet(id.zoom()))
}
