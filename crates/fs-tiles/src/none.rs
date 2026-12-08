//! No tile source.
//!
//! Pattern: Null Object – a program nobody gave a map to still has the interface; it says "not possible" instead
//! of "no such tile", which would look like an empty map.

use async_trait::async_trait;
use fs_delivery::{Reach, SourceId, Sourced, Terms};
use fs_types::coded::Coded;

use crate::{TileCode, TileData, TileId, TileSource};

/// Pattern: Null Object – `tile.read` is unsupported, with its reason.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTiles;

impl Sourced for NoTiles {
    fn id(&self) -> &SourceId {
        todo!()
    }
    fn terms(&self) -> &Terms {
        todo!()
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl TileSource for NoTiles {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        todo!("{id:?}")
    }
}
