//! The sources that are open, and a source that answers only where its record says.
//!
//! Pattern: Decorator – [`Scoped`] wraps one source and answers "no such tile" outside its applicability, so a
//! [`crate::TileChain`] (unchanged, always anonymous) can be built from a profile with areas and zoom ranges.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;

use crate::{
    Applicability, SourceInfo, SourceName, TileChain, TileCode, TileData, TileId, TileSource,
};

/// Pattern: Value object – the sources the host has opened (records that are enabled), by their name in the host's
/// source list. Only enabled records are in here: a disabled or unverified record is simply absent.
#[derive(Default)]
pub struct OpenedSources(HashMap<SourceName, Arc<dyn TileSource>>);

impl OpenedSources {
    /// Nothing is open.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same set with `source` open under `name`.
    #[must_use]
    pub fn with(mut self, name: SourceName, source: Arc<dyn TileSource>) -> Self {
        self.0.insert(name, source);
        self
    }

    /// The source open under `name`.
    #[must_use]
    pub fn get(&self, name: &SourceName) -> Option<&Arc<dyn TileSource>> {
        self.0.get(name)
    }
}

/// What a profile built: the chain, and the links it had to leave out because their source is not open.
pub struct ChainBuilt {
    /// The chain, in the order of the profile.
    pub chain: TileChain,
    /// The names of the links left out (a country package line whose source is disabled), to show the person.
    pub skipped: Vec<SourceName>,
}

/// Pattern: Decorator – a source that answers inside its applicability only; outside it says "no such tile" and does
/// not ask the source. Its id, terms and reach are the source's own, so the credit of the link stays.
pub struct Scoped {
    inner: Arc<dyn TileSource>,
    applies: Applicability,
}

impl Scoped {
    /// `inner`, answering where `applies` says.
    #[must_use]
    pub fn new(inner: Arc<dyn TileSource>, applies: Applicability) -> Self {
        Self { inner, applies }
    }
}

impl Sourced for Scoped {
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
impl TileSource for Scoped {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        let _ = (&self.inner, &self.applies, id);
        todo!("SC-3")
    }

    fn info(&self) -> Option<SourceInfo> {
        todo!("SC-3")
    }
}
