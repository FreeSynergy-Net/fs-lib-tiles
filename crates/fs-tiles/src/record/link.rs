//! One source of a chain, with what the chain must know about it.
//!
//! Pattern: Adapter – a [`TileSource`] (what answers) paired with its record and scope (what it may be asked), so
//! `fs_delivery::SourceChain` can choose among tile sources it knows nothing else about.

use std::sync::Arc;

use fs_delivery::{
    Reach, Recorded, Scope, SourceId, SourceKindName, SourceRecord, Sourced, Status, Terms,
};

use fs_kernel_types::coded::Coded;

use super::TileSourceRecord;
use super::supplied::supplied_record;
use super::tile_record::scope_of;
use crate::{TileCode, TileSource};

/// Pattern: Adapter – a tile source with the record and scope a chain asks about. Its id, terms and reach are the
/// source's own, so the credit of the answering link stays.
pub struct TileLink {
    source: Arc<dyn TileSource>,
    base: SourceRecord,
    scope: Scope,
    chain_id: SourceId,
    kind: SourceKindName,
}

impl TileLink {
    /// `source`, as the catalog describes it in `record`: the chain asks it only where the record's scope covers.
    /// The record is the one truth of the link: a source whose terms or reach differ from the record's is refused, so
    /// the credit and the privacy switch never read two answers.
    ///
    /// # Errors
    /// `policy`: the source says other terms or another reach than the record.
    pub fn new(
        source: Arc<dyn TileSource>,
        record: &TileSourceRecord,
    ) -> Result<Self, Coded<TileCode>> {
        if source.terms() != record.terms() || source.reach() != record.reach() {
            return Err(Coded::new(TileCode::Policy).with_text("limit", "link-terms"));
        }
        Ok(Self {
            chain_id: source.id().clone(),
            kind: tile_kind(),
            base: record.base().clone(),
            scope: scope_of(&record.area()),
            source,
        })
    }

    /// A source the host made itself and holds in process, with no catalog entry: it covers everything and is
    /// enabled. Its record is `SourceRecord::host_supplied` made from the source's own terms and reach: no licence, no
    /// check, never shown as verified, and the record agrees with the source by construction.
    #[must_use]
    pub fn host_supplied(source: Arc<dyn TileSource>) -> Self {
        Self {
            chain_id: source.id().clone(),
            kind: tile_kind(),
            base: supplied_record(source.terms(), source.reach(), Status::Enabled),
            scope: Scope::everything(),
            source,
        }
    }

    /// A link made of exactly these parts: the kit builds sources of any kind, scope and state with it.
    #[cfg(feature = "conformance")]
    #[must_use]
    pub(crate) fn described(
        source: Arc<dyn TileSource>,
        base: SourceRecord,
        kind: SourceKindName,
        scope: Scope,
    ) -> Self {
        Self {
            chain_id: source.id().clone(),
            source,
            base,
            kind,
            scope,
        }
    }

    /// The same link under another id inside its chain (two links that say the same id stay two links).
    #[must_use]
    pub(crate) fn renamed(mut self, chain_id: SourceId) -> Self {
        self.chain_id = chain_id;
        self
    }

    /// The source to ask.
    #[must_use]
    pub fn source(&self) -> &Arc<dyn TileSource> {
        &self.source
    }

    /// The id the source itself reports (the credit goes to it).
    #[must_use]
    pub fn source_id(&self) -> &SourceId {
        self.source.id()
    }
}

impl Sourced for TileLink {
    fn id(&self) -> &SourceId {
        &self.chain_id
    }

    fn terms(&self) -> &Terms {
        self.source.terms()
    }

    fn reach(&self) -> Reach {
        self.source.reach()
    }
}

impl Recorded for TileLink {
    fn record(&self) -> &SourceRecord {
        &self.base
    }

    fn kind(&self) -> SourceKindName {
        self.kind.clone()
    }

    fn scope(&self) -> &Scope {
        &self.scope
    }
}

/// The kind of every record of this crate: a checked word.
fn tile_kind() -> SourceKindName {
    SourceKindName::parse("tile").unwrap_or_else(|_| unreachable!("`tile` is a checked word"))
}
