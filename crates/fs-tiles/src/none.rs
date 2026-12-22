//! No tile source.
//!
//! Pattern: Null Object – a program nobody gave a map to still has the interface; it says "not possible" instead
//! of "no such tile", which would look like an empty map.

use std::sync::LazyLock;

use async_trait::async_trait;
use fs_delivery::{Reach, SourceId, Sourced, Terms};
use fs_kernel_interfaces::Capabilities;
use fs_kernel_types::coded::Coded;

use crate::{TileCode, TileData, TileId, TileSource};

/// Why there is nothing to read: the key of the code, which the program words.
pub(crate) fn no_source() -> String {
    Coded::new(TileCode::SourceUnavailable).erase().to_string()
}

/// Pattern: Null Object – `tile.read` is unsupported, with its reason.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTiles;

impl Sourced for NoTiles {
    /// # Panics
    /// Never: the name is a constant that is no address.
    fn id(&self) -> &SourceId {
        static ID: LazyLock<SourceId> =
            LazyLock::new(|| SourceId::local("none").expect("`none` is a local name"));
        &ID
    }
    fn terms(&self) -> &Terms {
        static TERMS: LazyLock<Terms> = LazyLock::new(Terms::default);
        &TERMS
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl TileSource for NoTiles {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        let _ = id;
        Err(Coded::new(TileCode::SourceUnavailable))
    }

    fn capabilities(&self) -> Capabilities {
        let mut caps = Capabilities::new("tiles:none");
        caps.unsupported("tile.read", no_source());
        caps
    }
}
