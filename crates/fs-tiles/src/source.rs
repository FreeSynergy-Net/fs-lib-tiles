//! The interface of a tile source.
//!
//! Pattern: Strategy – callers (cache, region download, map) depend on this trait only, so the origin of tiles
//! can change freely. Its one capability, `tile.read`, is what [`TileSource::tile`] does (ADR 0045).

use async_trait::async_trait;
use fs_delivery::Sourced;
use fs_kernel_interfaces::Capabilities;
use fs_kernel_types::coded::Coded;

use crate::{DataVersion, SourceInfo, TileCode, TileData, TileId};

/// Pattern: Strategy – where tiles come from, one tile per call. Kit: `fs_tiles::kit::check_tile_source`
/// (feature `conformance`).
#[async_trait]
pub trait TileSource: Sourced {
    /// The tile as uncompressed MVT; `Ok(None)` = this source has no such tile (not an error).
    ///
    /// # Errors
    /// The source could not answer.
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>>;

    /// Zoom range and bounds, when known.
    fn info(&self) -> Option<SourceInfo> {
        None
    }

    /// The version of the data behind the source, once known.
    fn version(&self) -> Option<DataVersion> {
        None
    }

    /// Learn the version if it is not known yet. Failing is no failure of a tile: a cache may hold it.
    ///
    /// # Errors
    /// The source could not be asked.
    async fn refresh(&self) -> Result<(), Coded<TileCode>> {
        Ok(())
    }

    /// What this source can do. A source that cannot serve tiles overrides this and says why.
    fn capabilities(&self) -> Capabilities {
        let mut caps = Capabilities::new(format!("tiles:{}", self.id()));
        caps.supported("tile.read");
        caps
    }
}
