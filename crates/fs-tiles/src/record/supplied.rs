//! The record of a source nobody catalogued.
//!
//! Pattern: Prototype – a host-supplied source (made in process, no catalog entry) gets a record of its own kind: it
//! claims no more than the source's own credit, so the chain can ask the same questions of every source.

use fs_delivery::{
    Attribution, Cells, Checked, EndpointTemplate, RemoteRules, SourceKindName, SourceRecord,
    StaleLimit, Status, Terms,
};
use fs_kernel_license::LicenseName;
use fs_kernel_types::{BasicValue, Date, ObjectName, Reference, Text, TextObject, Translated};

/// The day a host-supplied source is "checked": a constant of the adapter.
const SUPPLIED_ON: &str = "2026-12-15";

/// The record of a source nobody catalogued, in the state `status`. Every step is a constant: it cannot fail.
pub(crate) fn supplied_record(credit: Option<&Attribution>, status: Status) -> SourceRecord {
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
    let draft = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap_or_else(|_| fixed("kind")),
        name,
        endpoint,
        terms,
        LicenseName::parse("CC0-1.0").unwrap_or_else(|_| fixed("licence")),
    );
    if status == Status::Unverified {
        return draft;
    }
    let mut record = draft.verified(Checked::new(day, research), &Cells::none());
    record
        .enable(&day, &StaleLimit::shipped())
        .unwrap_or_else(|_| fixed("enable"));
    if status == Status::Disabled {
        record.disable();
    }
    record
}
