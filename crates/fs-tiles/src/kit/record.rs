//! The rules of a tile source record.
//!
//! Pattern: Strategy – each rule is one promise; the generic rules of the delivery kit run first through `Recorded`
//! (stale check, secret not in the query when a header is offered, forbidden-host floor, ...), then the tile part.

use std::sync::Mutex;

use async_trait::async_trait;
use fs_delivery::kit::{RecordCase, check_source_record};
use fs_delivery::{Recorded, Sourced, Use};
use fs_kernel_decision::Ruling;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::TilesKitCode;
use crate::{Crs, Readers, TileKind, TileLimits, TileSourceRecord, Zoom, tile_want};

/// What the suite runs on: the record, the generic data around it and the readers of the host.
pub struct TileRecordFixture<'a> {
    /// The record under test.
    pub record: &'a TileSourceRecord,
    /// What the delivery kit needs (today, stale limit, rules, known licences); taken by the first rule.
    pub case: Mutex<Option<RecordCase<'a>>>,
    /// The readers that are loaded.
    pub readers: &'a Readers,
}

/// The suite every [`TileSourceRecord`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct TileRecordSuite;

/// Runs [`TileRecordSuite`] on `record`. The rules:
/// - `tile-record.generic-rules-hold`: `fs_delivery::kit::check_source_record` is conformant on `record`;
/// - `tile-record.kind-has-reader`: a reader of the kind is loaded in `readers`;
/// - `tile-record.matrix-is-readable`: Web-Mercator, and a matrix set exactly where the kind (WMTS) asks for one;
/// - `tile-record.scope-matches-area`: the scope covers the tiles of the area and zoom range and refuses a level above;
/// - `tile-record.offline-matches-terms`: an offline credit only on a record whose terms allow offline use.
pub async fn check_tile_record(
    record: &TileSourceRecord,
    case: RecordCase<'_>,
    readers: &Readers,
) -> Report {
    let mut fixture = TileRecordFixture {
        record,
        case: Mutex::new(Some(case)),
        readers,
    };
    run(&TileRecordSuite, &mut fixture, &Options::default()).await
}

/// One promise.
struct Promise {
    id: RuleId,
    code: TilesKitCode,
    holds: fn(&TileRecordFixture<'_>) -> bool,
}

#[async_trait(?Send)]
impl<'a> Rule<TileRecordFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut TileRecordFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture))
    }
}

/// The promise that the generic rules hold: they are async, so it is a rule of its own.
struct GenericRulesHold;

#[async_trait(?Send)]
impl<'a> Rule<TileRecordFixture<'a>> for GenericRulesHold {
    fn id(&self) -> RuleId {
        RuleId::new("tile-record.generic-rules-hold")
    }

    async fn check(&self, fixture: &mut TileRecordFixture<'a>, _cx: &Cx) -> Verdict {
        let case = fixture.case.lock().ok().and_then(|mut held| held.take());
        let Some(case) = case else {
            return TilesKitCode::Generic.unless(false);
        };
        let report = check_source_record(fixture.record as &dyn Recorded, case).await;
        TilesKitCode::Generic.unless(report.failures.is_empty())
    }
}

fn matrix_is_readable(f: &TileRecordFixture<'_>) -> bool {
    let wants_set = f.record.reader_kind() == TileKind::Wmts;
    matches!(f.record.matrix().crs(), Crs::WebMercator)
        && f.record.matrix().set().is_some() == wants_set
}

fn scope_matches_area(f: &TileRecordFixture<'_>) -> bool {
    let reach = fs_delivery::Reach::Network;
    let Some(inside) = f.record.area().tiles().next() else {
        return false;
    };
    let covers = |tile| {
        f.record
            .scope()
            .covers(&tile_want(tile, Use::Show, reach))
            .is_yes()
    };
    let says_yes = covers(inside) && f.record.answers_at(inside);
    let above = Zoom::new(
        f.record.zooms().max().level().saturating_add(1),
        &TileLimits::default(),
    )
    .ok()
    .and_then(|zoom| crate::TileId::new(zoom, 0, 0).ok());
    let refuses_above = above.is_none_or(|tile| !covers(tile));
    says_yes && refuses_above
}

fn offline_matches_terms(f: &TileRecordFixture<'_>) -> bool {
    f.record.offline_credit().is_none()
        || matches!(f.record.terms().allows(Use::Offline), Ruling::Yes(()))
}

impl<'a> Suite<TileRecordFixture<'a>> for TileRecordSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.record")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<TileRecordFixture<'a>>>> {
        let promise = |id: &'static str, code, holds| -> Box<dyn Rule<TileRecordFixture<'a>>> {
            Box::new(Promise {
                id: RuleId::new(id),
                code,
                holds,
            })
        };
        vec![
            Box::new(GenericRulesHold),
            promise("tile-record.kind-has-reader", TilesKitCode::Kind, |f| {
                f.readers.of(f.record.reader_kind()).is_some()
            }),
            promise(
                "tile-record.matrix-is-readable",
                TilesKitCode::Matrix,
                matrix_is_readable,
            ),
            promise(
                "tile-record.scope-matches-area",
                TilesKitCode::Scope,
                scope_matches_area,
            ),
            promise(
                "tile-record.offline-matches-terms",
                TilesKitCode::Offline,
                offline_matches_terms,
            ),
        ]
    }
}
