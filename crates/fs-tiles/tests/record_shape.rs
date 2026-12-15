//! The shape of the tile source record and the chain profile: what the compiler and the names promise before any body
//! exists (SC-2).
//!
//! Pattern: Specification – each test is one promise of the interface; none calls a `todo!()` body.

use fs_delivery::{Recorded, Sourced};
use fs_interfaces::object::{Keyed, ProfileRef};
use fs_tiles::{
    Applicability, ChainBuilt, ChainLink, ChainProfile, ChainSubject, LinkRole, OpenedSources,
    ReaderKind, Readers, Scoped, SourceName, TileKind, TileSource, TileSourceRecord,
};

fn send_sync<T: Send + Sync>() {}

#[test]
fn the_record_extends_the_generic_record_and_is_a_source() {
    send_sync::<TileSourceRecord>();
    send_sync::<ChainProfile>();
    send_sync::<Readers>();
    send_sync::<OpenedSources>();
    send_sync::<Scoped>();
    // A tile record is `Sourced` and `Recorded`: the one record check of the delivery kit runs on it.
    let _: Option<&dyn Sourced> = None::<&TileSourceRecord>.map(|r| r as &dyn Sourced);
    let _: Option<&dyn Recorded> = None::<&TileSourceRecord>.map(|r| r as &dyn Recorded);
    // The decorator is a tile source like any other.
    let _: Option<&dyn TileSource> = None::<&Scoped>.map(|r| r as &dyn TileSource);
    // A reader is an object: the registry holds it behind the trait.
    let _: Option<&dyn ReaderKind> = None;
}

#[test]
fn the_six_kinds_are_a_closed_set() {
    let all = [
        TileKind::Xyz,
        TileKind::Wmts,
        TileKind::Wms,
        TileKind::VectorTiles,
        TileKind::PmtilesFile,
        TileKind::PmtilesHttp,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn the_profile_is_data_and_its_subject_is_named() {
    assert_eq!(ChainSubject.key(), "map-chain");
    let link = ChainLink::new(
        SourceName::new("world-base").unwrap(),
        Applicability::everywhere(),
        LinkRole::Primary,
    );
    assert_eq!(link.source().as_str(), "world-base");
    assert_eq!(*link.applies(), Applicability::default());
    assert_eq!(link.role(), LinkRole::Primary);
    assert!(ProfileRef::named("default").is_ok());
}

#[test]
fn a_built_chain_reports_what_it_left_out() {
    fn shape(built: &ChainBuilt) -> usize {
        built.skipped.len()
    }
    let _ = shape;
}

#[cfg(feature = "conformance")]
#[test]
fn the_suites_carry_the_rows_of_the_cut() {
    use fs_kernel_types_conformance::Suite;
    use fs_tiles::kit::{
        AttributionFixture, AttributionSuite, ProfileFixture, ProfileSuite, TileRecordFixture,
        TileRecordSuite,
    };
    fn ids<'a, F: 'a, S: Suite<F>>(suite: &S) -> Vec<&'static str> {
        suite
            .rules()
            .iter()
            .map(|rule| {
                assert!(rule.id().is_well_formed());
                rule.id().as_str()
            })
            .collect()
    }
    let record = ids::<TileRecordFixture<'_>, _>(&TileRecordSuite);
    for row in [
        "tile-record.generic-rules-hold",
        "tile-record.kind-has-reader",
        "tile-record.matrix-is-readable",
        "tile-record.area-and-zoom-sane",
        "tile-record.offline-matches-terms",
    ] {
        assert!(record.contains(&row), "{row}");
    }
    let profile = ids::<ProfileFixture<'_>, _>(&ProfileSuite);
    for row in [
        "chain-profile.every-link-reachable",
        "chain-profile.order-is-data",
        "chain-profile.skips-are-told",
        "chain-profile.chain-is-anonymous",
    ] {
        assert!(profile.contains(&row), "{row}");
    }
    assert_eq!(
        ids::<AttributionFixture<'_>, _>(&AttributionSuite),
        ["tile-credits.every-used-source-shown"]
    );
}
