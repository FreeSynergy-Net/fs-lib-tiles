//! Tiles held in memory (tests, tiny built-in maps).
//!
//! Pattern: Strategy – the simplest [`TileSource`], a map from tile to data.

use std::collections::HashMap;

use async_trait::async_trait;
use fs_delivery::{Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;

use crate::{TileCode, TileData, TileId, TileSource};

/// Pattern: Strategy – tiles held in memory.
pub struct MemoryTiles {
    id: SourceId,
    terms: Terms,
    tiles: HashMap<TileId, TileData>,
}

impl MemoryTiles {
    /// An empty source.
    #[must_use]
    pub fn new(id: SourceId, terms: Terms) -> Self {
        Self {
            id,
            terms,
            tiles: HashMap::new(),
        }
    }

    /// Adds or replaces a tile.
    pub fn insert(&mut self, id: TileId, data: TileData) {
        self.tiles.insert(id, data);
    }
}

impl Sourced for MemoryTiles {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl TileSource for MemoryTiles {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        Ok(self.tiles.get(&id).cloned())
    }
}
