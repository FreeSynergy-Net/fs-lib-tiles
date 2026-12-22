//! Read-through cache around any tile source.
//!
//! Pattern: Decorator – a [`TileSource`] that wraps another one: hit -> cache, miss -> inner source, then store. A
//! tile stays until a fetch replaced it, also when its keep time is over. Keeping a copy to ask less often is
//! `Use::Cache`; answering without the source (it failed, it cannot be reached, the copy is past its time) is
//! `Use::Offline` as well.

#[cfg(test)]
mod tests;

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{DataVersion, Reach, SourceId, Sourced, Terms, Use};
use fs_kernel_decision::Ruling;
use fs_kernel_interfaces::Capabilities;
use fs_kernel_types::coded::Coded;
use fs_tiles::{SourceInfo, TileCode, TileData, TileId, TileSource};

use crate::TileStore;
use crate::store::Shelf;

/// Pattern: Decorator – read-through disk cache around any [`TileSource`]. Kit: `fs_tiles_cache::kit::check_decorator`
/// (feature `conformance`).
pub struct Cached<S: TileSource> {
    inner: S,
    /// `None`: the terms of the source forbid caching.
    store: Option<Arc<TileStore>>,
    /// The terms also allow a copy to answer when the source does not.
    offline: bool,
}

impl<S: TileSource> Cached<S> {
    /// Wraps `inner`. If its terms forbid caching, every tile comes from `inner` and `store` is never touched.
    #[must_use]
    pub fn new(inner: S, store: Arc<TileStore>) -> Self {
        let may = |what| matches!(inner.terms().allows(what), Ruling::Yes(()));
        let (cache, offline) = (may(Use::Cache), may(Use::Offline));
        Self {
            inner,
            store: cache.then_some(store),
            offline,
        }
    }

    /// Where the data as far as known is filed. Offline it is the last version seen, so what is cached still
    /// answers; versions never mix.
    fn shelf(&self, store: &TileStore) -> Shelf {
        let source = self.inner.id().cache_key();
        let version = match self.inner.version() {
            Some(version) => {
                store.remember_version(source, &version);
                Some(version)
            }
            None => store.known_version(source),
        };
        Shelf::of(source, version.as_ref())
    }

    async fn through(
        &self,
        store: &TileStore,
        id: TileId,
    ) -> Result<Option<TileData>, Coded<TileCode>> {
        // Fails while the source cannot be reached; then a copy answers only where offline use is allowed.
        let reached = self.inner.refresh().await.is_ok();
        let filed = self.shelf(store);
        let keep = store.limits().keep_for(self.inner.terms());
        if (reached || self.offline)
            && let Some(tile) = store.fresh(filed, id, keep)
        {
            return Ok(Some(tile));
        }
        match self.inner.tile(id).await {
            Ok(Some(tile)) => {
                // Only under the version it was asked under: the archive may have changed while this read was on
                // its way, and these bytes may be of either version. A failing cache write must not fail the read.
                if self.shelf(store) == filed {
                    let _ = store.put(filed, id, &tile);
                }
                Ok(Some(tile))
            }
            Ok(None) => {
                store.forget(filed, id);
                Ok(None)
            }
            // A source that answers too much is not covered up, nor is any failure without offline use.
            Err(e) if e.code() == TileCode::TooLarge || !self.offline => Err(e),
            // An old tile is better than none while the source is away.
            Err(e) => store.stale(filed, id).map_or(Err(e), |tile| Ok(Some(tile))),
        }
    }
}

impl<S: TileSource> Sourced for Cached<S> {
    fn id(&self) -> &SourceId {
        self.inner.id()
    }
    fn terms(&self) -> &Terms {
        self.inner.terms()
    }
    fn reach(&self) -> Reach {
        self.inner.reach()
    }
}

#[async_trait]
impl<S: TileSource> TileSource for Cached<S> {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        match &self.store {
            Some(store) => self.through(store, id).await,
            None => self.inner.tile(id).await,
        }
    }
    fn info(&self) -> Option<SourceInfo> {
        self.inner.info()
    }
    fn version(&self) -> Option<DataVersion> {
        self.inner.version()
    }
    async fn refresh(&self) -> Result<(), Coded<TileCode>> {
        self.inner.refresh().await
    }
    fn capabilities(&self) -> Capabilities {
        self.inner.capabilities()
    }
}
