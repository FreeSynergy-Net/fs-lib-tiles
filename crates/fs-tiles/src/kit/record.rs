//! The rules of a tile source record.
//!
//! Pattern: Strategy – each rule is one promise; the generic rules of the delivery kit run first through
//! `Recorded` (stale check, secret not in the query when a header is offered, forbidden-host floor, ...), then the tile
//! part. Interfaces only (SC-2): the checks are `todo!()` until SC-3, and mutants come with them.

#![allow(
    clippy::todo,
    clippy::needless_pass_by_value,
    reason = "SC-2 delivers interfaces only: every body is todo!() until SC-3 (CUT-map-sources-catalog.md section 6)"
)]

use async_trait::async_trait;
use fs_delivery::kit::RecordCase;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::TilesKitCode;
use crate::{Readers, TileLimits, TileSourceRecord};

/// What the suite runs on: the record, the generic data around it, the readers and the limits of the host.
pub struct TileRecordFixture<'a> {
    /// The record under test.
    pub record: &'a TileSourceRecord,
    /// What the delivery kit needs (today, stale limit, rules, known licences).
    pub case: RecordCase<'a>,
    /// The readers that are loaded.
    pub readers: &'a Readers,
    /// The limits of tile work.
    pub limits: &'a TileLimits,
}

/// The suite every [`TileSourceRecord`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct TileRecordSuite;

/// Runs [`TileRecordSuite`] on `record`. The rules:
/// - `tile-record.generic-rules-hold`: `fs_delivery::kit::check_source_record` is conformant on `record`;
/// - `tile-record.kind-has-reader`: a reader of the kind is loaded in `readers`;
/// - `tile-record.matrix-is-readable`: Web-Mercator, and a matrix set exactly where the kind (WMTS) asks for one;
/// - `tile-record.area-and-zoom-sane`: the zoom range is within `limits` and the box is a box of the world;
/// - `tile-record.offline-matches-terms`: an offline credit only on a record whose terms allow offline use.
pub async fn check_tile_record(
    record: &TileSourceRecord,
    case: RecordCase<'_>,
    readers: &Readers,
    limits: &TileLimits,
) -> Report {
    let mut fixture = TileRecordFixture {
        record,
        case,
        readers,
        limits,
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
            promise(
                "tile-record.generic-rules-hold",
                TilesKitCode::Generic,
                |_| todo!("SC-3"),
            ),
            promise("tile-record.kind-has-reader", TilesKitCode::Kind, |_| {
                todo!("SC-3")
            }),
            promise(
                "tile-record.matrix-is-readable",
                TilesKitCode::Matrix,
                |_| todo!("SC-3"),
            ),
            promise("tile-record.area-and-zoom-sane", TilesKitCode::Area, |_| {
                todo!("SC-3")
            }),
            promise(
                "tile-record.offline-matches-terms",
                TilesKitCode::Offline,
                |_| todo!("SC-3"),
            ),
        ]
    }
}
