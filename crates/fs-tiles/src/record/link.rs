//! One source of a chain, with what the chain must know about it.
//!
//! Pattern: Adapter – a [`TileSource`] (what answers) paired with its record and scope (what it may be asked), so
//! `fs_delivery::SourceChain` can choose among tile sources it knows nothing else about.

use std::sync::Arc;

use fs_delivery::{
    Attribution, Cells, Checked, EndpointTemplate, Reach, Recorded, RemoteRules, Scope, SourceId,
    SourceKindName, SourceRecord, Sourced, StaleLimit, Terms,
};
use fs_kernel_license::LicenseName;
use fs_kernel_types::{BasicValue, Date, ObjectName, Reference, Text, TextObject, Translated};

use super::TileSourceRecord;
use super::tile_record::scope_of;
use crate::TileSource;

/// The day a host-supplied source is "checked": the day this adapter was written, a constant of the adapter.
const SUPPLIED_ON: &str = "2026-12-15";

/// Pattern: Adapter – a tile source with the record and scope a chain asks about. Its id, terms and reach are the
/// source's own, so the credit of the answering link stays.
pub struct TileLink {
    source: Arc<dyn TileSource>,
    base: SourceRecord,
    scope: Scope,
    chain_id: SourceId,
}

impl TileLink {
    /// `source`, as the catalog describes it in `record`: the chain asks it only where the record's scope covers.
    #[must_use]
    pub fn new(source: Arc<dyn TileSource>, record: &TileSourceRecord) -> Self {
        Self {
            chain_id: source.id().clone(),
            base: record.base().clone(),
            scope: scope_of(&record.area()),
            source,
        }
    }

    /// A source the host made itself and holds in process, with no catalog entry: it covers everything and is
    /// enabled. Its record claims no more than the source's own credit; the licence field is `CC0-1.0` only because a
    /// record without a credit cannot be enabled otherwise (card in CHECKLIST.md: a host-supplied flavour of the
    /// record in `fs-delivery`).
    #[must_use]
    pub fn host_supplied(source: Arc<dyn TileSource>) -> Self {
        Self {
            chain_id: source.id().clone(),
            base: supplied_record(source.terms().attribution()),
            scope: Scope::everything(),
            source,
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

/// An enabled record for a source nobody catalogued. Every step is a constant: it cannot fail.
fn supplied_record(credit: Option<&Attribution>) -> SourceRecord {
    let fixed = |what: &str| -> ! { unreachable!("a constant of the adapter is valid: {what}") };
    let name = TextObject::new(
        ObjectName::parse("source.host-supplied").unwrap_or_else(|_| fixed("name")),
        Translated::plain(Text::parse("Host-supplied tiles").unwrap_or_else(|_| fixed("text"))),
    );
    let endpoint = EndpointTemplate::parse(
        "https://host-supplied.invalid/{z}/{x}/{y}",
        &RemoteRules::default(),
    )
    .unwrap_or_else(|_| fixed("endpoint"));
    let terms = credit.cloned().map_or_else(Terms::default, |credit| {
        Terms::default().with_attribution(credit)
    });
    let day = Date::parse(SUPPLIED_ON).unwrap_or_else(|_| fixed("date"));
    let research = Reference::parse("https://freesynergy.net/host-supplied")
        .unwrap_or_else(|_| fixed("reference"));
    let mut record = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap_or_else(|_| fixed("kind")),
        name,
        endpoint,
        terms,
        LicenseName::parse("CC0-1.0").unwrap_or_else(|_| fixed("licence")),
    )
    .verified(Checked::new(day, research), &Cells::none());
    record
        .enable(&day, &StaleLimit::shipped())
        .unwrap_or_else(|_| fixed("enable"));
    record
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
        SourceKindName::parse("tile").unwrap_or_else(|_| unreachable!("`tile` is a checked word"))
    }

    fn scope(&self) -> &Scope {
        &self.scope
    }
}
