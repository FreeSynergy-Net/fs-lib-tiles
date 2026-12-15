//! The rules of [`TileSource`].
//!
//! Pattern: Strategy – each rule is one promise.

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};
use futures_util::future::{FutureExt, LocalBoxFuture, join_all};

use super::TilesKitCode;
use crate::{TileData, TileId, TileLimits, TileSource};

/// What the source under test is said to hold.
#[derive(Clone, Debug, Default)]
pub struct Fixture {
    /// Tiles it has, with their bytes.
    pub present: Vec<(TileId, TileData)>,
    /// Tiles in its range that it does not have.
    pub absent: Vec<TileId>,
    /// The limits it runs under.
    pub limits: TileLimits,
}

/// What the suite runs on.
pub struct TileSourceFixture<'a> {
    /// The source.
    pub source: &'a dyn TileSource,
    /// What it holds.
    pub case: Fixture,
}

/// The suite every [`TileSource`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct TileSourceSuite;

/// Runs [`TileSourceSuite`] on `source`.
pub async fn check_tile_source(source: &dyn TileSource, case: &Fixture) -> Report {
    let mut fixture = TileSourceFixture {
        source,
        case: case.clone(),
    };
    run(&TileSourceSuite, &mut fixture, &Options::default()).await
}

fn readable(source: &dyn TileSource) -> bool {
    source.capabilities().is_supported("tile.read")
}

fn present<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        for (id, data) in &f.case.present {
            if !matches!(f.source.tile(*id).await, Ok(Some(got)) if got == *data) {
                return false;
            }
        }
        true
    }
    .boxed_local()
}

/// A source that cannot read says so on every call: a failure, never an empty map.
fn absent<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        for id in f.case.absent.iter().chain(&f.case.absent) {
            let answer = f.source.tile(*id).await;
            let right = if readable(f.source) {
                matches!(answer, Ok(None))
            } else {
                answer.is_err()
            };
            if !right {
                return false;
            }
        }
        true
    }
    .boxed_local()
}

fn within_limit<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        for (id, _) in &f.case.present {
            if let Ok(Some(got)) = f.source.tile(*id).await
                && got.size() > f.case.limits.tile_bytes()
            {
                return false;
            }
        }
        true
    }
    .boxed_local()
}

fn info<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    let holds = f.source.info().is_none_or(|i| {
        i.zooms().min() <= i.zooms().max() && i.zooms().max() <= f.case.limits.max_zoom()
    });
    async move { holds }.boxed_local()
}

fn capability<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    let caps = f.source.capabilities();
    let holds = caps.is_supported("tile.read")
        || caps
            .why_not("tile.read")
            .is_some_and(|why| !why.reason().is_empty());
    async move { holds }.boxed_local()
}

fn concurrent<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        let ids = f.case.present.iter().map(|(id, _)| *id);
        for id in ids.chain(f.case.absent.iter().copied()) {
            let alone = f.source.tile(id).await.map_err(|e| e.code());
            let together = join_all((0..16).map(|_| f.source.tile(id))).await;
            if together
                .into_iter()
                .any(|a| a.map_err(|e| e.code()) != alone)
            {
                return false;
            }
        }
        true
    }
    .boxed_local()
}

fn sourced<'f>(f: &'f TileSourceFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        fs_delivery::kit::check_sourced(f.source)
            .await
            .is_conformant()
    }
    .boxed_local()
}

type Holds = for<'f, 'a> fn(&'f TileSourceFixture<'a>) -> LocalBoxFuture<'f, bool>;

/// One promise.
struct Promise {
    id: &'static str,
    code: TilesKitCode,
    holds: Holds,
}

#[async_trait(?Send)]
impl<'a> Rule<TileSourceFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        RuleId::new(self.id)
    }

    async fn check(&self, fixture: &mut TileSourceFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture).await)
    }
}

impl<'a> Suite<TileSourceFixture<'a>> for TileSourceSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.source")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<TileSourceFixture<'a>>>> {
        let table: [(&'static str, TilesKitCode, Holds); 7] = [
            (
                "source.present-is-byte-equal",
                TilesKitCode::Present,
                present,
            ),
            ("source.absent-is-none", TilesKitCode::Absent, absent),
            (
                "source.answer-within-limit",
                TilesKitCode::TooLarge,
                within_limit,
            ),
            ("source.info-in-range", TilesKitCode::Info, info),
            (
                "source.names-tile-read",
                TilesKitCode::Capability,
                capability,
            ),
            (
                "source.concurrent-same",
                TilesKitCode::Concurrent,
                concurrent,
            ),
            ("source.is-sourced", TilesKitCode::Sourced, sourced),
        ];
        table
            .into_iter()
            .map(
                |(id, code, holds)| -> Box<dyn Rule<TileSourceFixture<'a>>> {
                    Box::new(Promise { id, code, holds })
                },
            )
            .collect()
    }
}
