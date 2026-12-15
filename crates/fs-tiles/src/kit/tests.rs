//! Each tile row of the kit fails on its own hostile fixture, and a good fixture passes every row.
//!
//! Pattern: Test Double (mutant) – one hostile object per row; the report must name exactly that row.

use std::sync::Arc;
use std::time::Duration;

use fs_delivery::kit::RecordCase;
use fs_delivery::{
    Attribution, Covered, Dimension, DimensionName, EndpointTemplate, Facet, LoginNeed, Permission,
    PlainHttp, RemoteRuleValues, RemoteRules, Scope, ScopeReason, SourceId, SourceKindName,
    SourceRecord, StaleLimit, Terms,
};
use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_license::{KnownPolicies, LicenseKey, LicenseName, Policy};
use fs_kernel_types::{BasicValue, Date, ObjectName, Reference, Text, TextObject, Translated};
use fs_kernel_types_conformance::Report;

use super::{check_tile_dimensions, check_tile_link_chain, check_tile_record};
use crate::{
    Coverage, MatrixSet, MemoryTiles, ReaderKind, Readers, TileKind, TileLimits, TileMatrix,
    TileSourceRecord, Zoom, ZoomRange,
};

struct Known;

impl KnownPolicies for Known {
    fn policy(&self, key: &LicenseKey) -> Option<Policy> {
        (key == &LicenseKey::parse("CC-BY-4.0").unwrap()).then(Policy::nothing)
    }
}

fn zoom(level: u8) -> Zoom {
    Zoom::new(level, &TileLimits::default()).unwrap()
}

fn world() -> Bounds {
    Bounds::new(
        Longitude::new(-180.0).unwrap(),
        Latitude::new(-80.0).unwrap(),
        Longitude::new(180.0).unwrap(),
        Latitude::new(80.0).unwrap(),
    )
    .unwrap()
}

pub(super) fn base(offline: Permission) -> SourceRecord {
    let name = TextObject::new(
        ObjectName::parse("source.example-tiles").unwrap(),
        Translated::plain(Text::parse("Example tiles").unwrap()),
    );
    let endpoint = EndpointTemplate::parse(
        "https://tiles.example.net/{z}/{x}/{y}.png",
        &RemoteRules::default(),
    )
    .unwrap();
    let terms = Terms::new(Permission::Allowed, offline, Permission::Forbidden)
        .with_attribution(Attribution::new("© Example").unwrap())
        .with_login(LoginNeed::Anonymous);
    let mut record = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        name,
        endpoint,
        terms,
        LicenseName::parse("CC-BY-4.0").unwrap(),
    )
    .with_reach(fs_delivery::Reach::Device)
    .verified(
        fs_delivery::Checked::new(
            Date::parse("2026-12-01").unwrap(),
            Reference::parse("https://example.org/research#1").unwrap(),
        ),
        &fs_delivery::Cells::none(),
    );
    record
        .enable(&Date::parse("2026-12-15").unwrap(), &StaleLimit::shipped())
        .unwrap();
    record
}

pub(super) fn good(kind: TileKind) -> TileSourceRecord {
    let area = Coverage::new(&world(), ZoomRange::new(zoom(2), zoom(8)).unwrap());
    let set = (kind == TileKind::Wmts).then(|| MatrixSet::parse("WEBMERCATOR").unwrap());
    TileSourceRecord::new(
        base(Permission::Forbidden),
        kind,
        area,
        TileMatrix::web_mercator(set),
    )
}

struct Reads(TileKind);

#[async_trait::async_trait]
impl ReaderKind for Reads {
    fn kind(&self) -> TileKind {
        self.0
    }
    async fn open(
        &self,
        _record: &TileSourceRecord,
        _env: &crate::OpenEnv<'_>,
    ) -> Result<Arc<dyn crate::TileSource>, fs_kernel_types::coded::Coded<crate::TileCode>> {
        Ok(Arc::new(MemoryTiles::new(
            SourceId::local("x").unwrap(),
            Terms::default(),
        )))
    }
}

fn readers(kind: TileKind) -> Readers {
    Readers::none().with(Arc::new(Reads(kind)))
}

fn rules() -> RemoteRules {
    RemoteRules::within_ceilings(RemoteRuleValues {
        connect: Duration::from_secs(5),
        read: Duration::from_secs(15),
        request: Duration::from_secs(30),
        redirects: 5,
        plain_http: PlainHttp::Refused,
        forbidden_hosts: Vec::new(),
        generic_agents: Vec::new(),
    })
    .unwrap()
}

async fn failed_record(record: &TileSourceRecord, readers: &Readers, today: &str) -> Vec<String> {
    let rules = rules();
    let case = RecordCase {
        today: Date::parse(today).unwrap(),
        stale: StaleLimit::shipped(),
        rules: &rules,
        licences: &Known,
    };
    names(&check_tile_record(record, case, readers).await, 5)
}

pub(super) fn no_failures() -> Vec<String> {
    Vec::new()
}

pub(super) fn names(report: &Report, checked: usize) -> Vec<String> {
    assert_eq!(report.checked, checked);
    report
        .failures
        .iter()
        .map(|f| f.rule.as_str().to_owned())
        .collect()
}

#[tokio::test]
async fn a_good_tile_record_passes_every_row() {
    let record = good(TileKind::Xyz);
    assert_eq!(
        failed_record(&record, &readers(TileKind::Xyz), "2026-12-15").await,
        no_failures()
    );
    let wmts = good(TileKind::Wmts);
    assert_eq!(
        failed_record(&wmts, &readers(TileKind::Wmts), "2026-12-15").await,
        no_failures()
    );
}

#[tokio::test]
async fn a_record_of_a_kind_without_a_reader_fails_the_kind_row() {
    let record = good(TileKind::Xyz);
    assert_eq!(
        failed_record(&record, &readers(TileKind::Wms), "2026-12-15").await,
        ["tile-record.kind-has-reader"]
    );
}

#[tokio::test]
async fn a_wmts_without_its_matrix_set_fails_the_matrix_row() {
    let area = Coverage::new(&world(), ZoomRange::new(zoom(2), zoom(8)).unwrap());
    let record = TileSourceRecord::new(
        base(Permission::Forbidden),
        TileKind::Wmts,
        area,
        TileMatrix::web_mercator(None),
    );
    assert_eq!(
        failed_record(&record, &readers(TileKind::Wmts), "2026-12-15").await,
        ["tile-record.matrix-is-readable"]
    );
}

/// A scope that covers everything: it does not say what the area says.
struct Everything;

impl Dimension for Everything {
    fn name(&self) -> DimensionName {
        DimensionName::parse("zoom").unwrap()
    }
    fn covers(&self, _asked: &Facet) -> Covered {
        Covered::Yes
    }
}

#[tokio::test]
async fn a_scope_that_does_not_follow_the_area_fails_the_scope_row() {
    let record = good(TileKind::Xyz).with_scope(Scope::everything().with(Box::new(Everything)));
    assert_eq!(
        failed_record(&record, &readers(TileKind::Xyz), "2026-12-15").await,
        ["tile-record.scope-matches-area"]
    );
}

#[tokio::test]
async fn an_offline_credit_against_forbidding_terms_fails_the_offline_row() {
    let credit = Attribution::new("© Example, data of 2026").unwrap();
    let record = good(TileKind::Xyz).with_offline_credit(credit.clone());
    assert_eq!(
        failed_record(&record, &readers(TileKind::Xyz), "2026-12-15").await,
        ["tile-record.offline-matches-terms"]
    );
    let allowed = TileSourceRecord::new(
        base(Permission::Allowed),
        TileKind::Xyz,
        good(TileKind::Xyz).area(),
        TileMatrix::web_mercator(None),
    )
    .with_offline_credit(credit);
    assert_eq!(
        failed_record(&allowed, &readers(TileKind::Xyz), "2026-12-15").await,
        no_failures()
    );
}

#[tokio::test]
async fn a_check_gone_stale_fails_the_generic_row() {
    let record = good(TileKind::Xyz);
    assert_eq!(
        failed_record(&record, &readers(TileKind::Xyz), "2031-12-15").await,
        ["tile-record.generic-rules-hold"]
    );
}

#[tokio::test]
async fn the_generic_chain_rows_pass_on_tile_links() {
    let report = check_tile_link_chain().await;
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert!(report.checked >= 12);
}

/// Says yes to every value, also to one it cannot read.
struct FailOpen;

impl Dimension for FailOpen {
    fn name(&self) -> DimensionName {
        DimensionName::parse("area").unwrap()
    }
    fn covers(&self, _asked: &Facet) -> Covered {
        let _ = ScopeReason::parse("never");
        Covered::Yes
    }
}

#[tokio::test]
async fn the_area_and_zoom_dimensions_fail_closed_and_a_fail_open_one_does_not() {
    let (area, zoom_report) =
        check_tile_dimensions(world(), ZoomRange::new(zoom(2), zoom(8)).unwrap()).await;
    assert!(area.failures.is_empty() && zoom_report.failures.is_empty());
    let open = fs_delivery::kit::check_dimension(
        &FailOpen,
        crate::AskedArea::facet(crate::TileId::new(zoom(2), 0, 0).unwrap()),
        Facet::new(
            DimensionName::parse("area").unwrap(),
            Box::new(crate::AskedZoom(zoom(1))),
        ),
    )
    .await;
    let failed: Vec<_> = open
        .failures
        .iter()
        .map(|f| f.rule.as_str().to_owned())
        .collect();
    assert_eq!(failed, ["dimension.wrong-type-is-no"]);
}
