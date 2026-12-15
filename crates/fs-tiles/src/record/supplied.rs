//! The record of a source nobody catalogued.
//!
//! Pattern: Null Object – a host-supplied source gets the record `SourceRecord::host_supplied` makes: no licence, no check,
//! no open cell, never shown as verified. Its terms and reach are the SOURCE's own, copied once: the record is the truth
//! of the link, and it says exactly what the host's source said, nothing more.

use fs_delivery::{
    EndpointTemplate, Reach, RemoteRules, SourceKindName, SourceRecord, Status, Terms,
};
use fs_kernel_types::{BasicValue, ObjectName, Text, TextObject, Translated};

/// The record of a host-supplied source with `terms` and `reach`, in the state `status` (`Enabled`, or `Disabled`).
/// Every step is a constant: it cannot fail.
pub(crate) fn supplied_record(terms: &Terms, reach: Reach, status: Status) -> SourceRecord {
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
    let mut record = SourceRecord::host_supplied(
        SourceKindName::parse("tile").unwrap_or_else(|_| fixed("kind")),
        name,
        endpoint,
        terms.clone(),
    )
    .with_reach(reach);
    if status != Status::Enabled {
        record.disable();
    }
    record
}
