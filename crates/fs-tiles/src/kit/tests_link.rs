//! The link rows fail on a hostile link, and a good link passes both.
//!
//! Pattern: Test Double (mutant) – one hostile link per row; the report must name exactly that row.

use std::sync::Arc;

use fs_delivery::{Permission, Recorded, SourceId, Sourced, Terms};

use super::tests::{base, good, names};
use super::{LinkMade, check_tile_link};
use crate::{MemoryTiles, TileCode, TileKind, TileLink, TileSource};

fn source(name: &str, terms: Terms) -> Arc<dyn TileSource> {
    Arc::new(MemoryTiles::new(SourceId::local(name).unwrap(), terms))
}

fn terms(offline: Permission) -> Terms {
    Terms::new(Permission::Allowed, offline, Permission::Forbidden)
}

async fn failed(link: &TileLink, made: LinkMade) -> Vec<String> {
    names(&check_tile_link(link, made).await, 2)
}

#[tokio::test]
async fn host_supplied_and_catalogued_links_pass_both_rows() {
    let supplied = TileLink::host_supplied(source("s", terms(Permission::Forbidden)));
    assert_eq!(
        failed(&supplied, LinkMade::HostSupplied).await,
        super::tests::no_failures()
    );
    let record = good(TileKind::Xyz);
    let same = source("c", record.terms().clone());
    let catalogued = TileLink::new(same, &record).unwrap();
    assert_eq!(
        failed(&catalogued, LinkMade::Catalogued).await,
        super::tests::no_failures()
    );
}

#[test]
fn a_source_that_says_other_terms_than_its_record_is_refused() {
    let record = good(TileKind::Xyz);
    let other = source("c", terms(Permission::Allowed));
    let refused = TileLink::new(other, &record).err().unwrap();
    assert_eq!(refused.code(), TileCode::Policy);
}

#[tokio::test]
async fn a_link_that_reads_other_terms_than_its_record_fails_the_truth_row() {
    // `described` skips the check of `TileLink::new`: the hostile link of the row.
    let record = good(TileKind::Xyz);
    let other = source("c", terms(Permission::Allowed));
    let hostile = TileLink::described(
        other,
        record.base().clone(),
        fs_delivery::SourceKindName::parse("tile").unwrap(),
        fs_delivery::Scope::everything(),
    );
    assert_eq!(
        failed(&hostile, LinkMade::Catalogued).await,
        ["tile-link.record-is-the-truth"]
    );
}

#[tokio::test]
async fn a_link_that_claims_a_licence_and_a_check_fails_the_host_supplied_row() {
    // A catalogued record (licence, check) under a link that says it was host-supplied.
    let record = base(Permission::Forbidden);
    let claimed = TileLink::described(
        source("c", record.terms().clone()),
        record,
        fs_delivery::SourceKindName::parse("tile").unwrap(),
        fs_delivery::Scope::everything(),
    );
    assert_eq!(
        failed(&claimed, LinkMade::HostSupplied).await,
        ["tile-link.host-supplied-claims-nothing"]
    );
}

#[tokio::test]
async fn a_host_supplied_link_reports_no_licence_and_no_check() {
    let supplied = TileLink::host_supplied(source("s", terms(Permission::Forbidden)));
    assert!(supplied.record().licence().name().is_none());
    assert!(supplied.record().checked().is_none());
}
