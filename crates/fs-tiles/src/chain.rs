//! Several sources as one.
//!
//! Pattern: Chain of Responsibility – the first source that has the tile wins; a refused id stops the chain.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{Reach, SourceId, Sourced, Terms};
use fs_types::coded::Coded;

use crate::{TileCode, TileData, TileId, TileSource};

/// Pattern: Chain of Responsibility – the order of the links is data of the host.
pub struct TileChain {
    links: Vec<Arc<dyn TileSource>>,
}

impl TileChain {
    /// The chain of `links`, first asked first.
    #[must_use]
    pub fn new(links: Vec<Arc<dyn TileSource>>) -> Self {
        Self { links }
    }
}

impl Sourced for TileChain {
    fn id(&self) -> &SourceId {
        todo!()
    }
    fn terms(&self) -> &Terms {
        todo!()
    }
    fn reach(&self) -> Reach {
        todo!()
    }
}

#[async_trait]
impl TileSource for TileChain {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        todo!("{id:?} {}", self.links.len())
    }
}
