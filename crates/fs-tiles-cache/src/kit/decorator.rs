//! The rules of a caching Decorator.
//!
//! Pattern: Strategy – each rule is one promise.

use async_trait::async_trait;
use fs_delivery::Use;
use fs_kernel_decision::Ruling;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};
use fs_tiles::TileSource;
use fs_tiles::kit::Fixture;
use futures_util::future::{FutureExt, LocalBoxFuture};

use super::CacheKitCode;
use crate::TileStore;

/// Pattern: Strategy (port) – makes the source behind the cache unreachable, as a network failure would: from then
/// on its `refresh` and `tile` fail.
pub trait Outage {
    /// The source is away from now on.
    fn begin(&self);
}

/// What the suite runs on.
pub struct DecoratorFixture<'a> {
    /// The source alone.
    pub inner: &'a dyn TileSource,
    /// The same source behind the cache.
    pub cached: &'a dyn TileSource,
    /// What the source holds.
    pub case: Fixture,
    /// The store the cache writes to; nothing else writes to it during the run.
    pub store: &'a TileStore,
    /// Entries of the store before the run.
    pub before: u64,
    /// Cuts off the source behind `cached`; used by the last rule only.
    pub outage: &'a dyn Outage,
}

/// The suite of a caching Decorator.
#[derive(Clone, Copy, Debug, Default)]
pub struct DecoratorSuite;

/// Runs [`DecoratorSuite`]: `cached` is `inner` behind a cache on `store`; `outage` cuts off the source behind
/// `cached`.
pub async fn check_decorator(
    inner: &dyn TileSource,
    cached: &dyn TileSource,
    case: &Fixture,
    store: &TileStore,
    outage: &dyn Outage,
) -> Report {
    let mut fixture = DecoratorFixture {
        inner,
        cached,
        case: case.clone(),
        store,
        before: store.stats().entries(),
        outage,
    };
    run(&DecoratorSuite, &mut fixture, &Options::default()).await
}

/// Every tile twice, so the second answer may come from the cache.
fn answers<'f>(f: &'f DecoratorFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        let present = f.case.present.iter().map(|(id, _)| *id);
        for id in present.chain(f.case.absent.iter().copied()) {
            let alone = f.inner.tile(id).await.map_err(|e| e.code());
            for _ in 0..2 {
                if f.cached.tile(id).await.map_err(|e| e.code()) != alone {
                    return false;
                }
            }
        }
        true
    }
    .boxed_local()
}

fn same_source<'f>(f: &'f DecoratorFixture<'_>) -> LocalBoxFuture<'f, bool> {
    let (inner, cached) = (f.inner, f.cached);
    let holds = cached.id() == inner.id()
        && cached.terms() == inner.terms()
        && cached.reach() == inner.reach()
        && cached.info() == inner.info()
        && cached.version() == inner.version();
    async move { holds }.boxed_local()
}

fn forbidden<'f>(f: &'f DecoratorFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        if matches!(f.inner.terms().allows(Use::Cache), Ruling::Yes(())) {
            return true;
        }
        for (id, _) in &f.case.present {
            let _ = f.cached.tile(*id).await;
        }
        f.store.stats().entries() == f.before
    }
    .boxed_local()
}

/// Terms without offline use: once the source is away, no copy stands in for it.
fn needs_offline<'f>(f: &'f DecoratorFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        if matches!(f.inner.terms().allows(Use::Offline), Ruling::Yes(())) {
            return true;
        }
        for (id, _) in &f.case.present {
            let _ = f.cached.tile(*id).await;
        }
        f.outage.begin();
        for (id, _) in &f.case.present {
            if f.cached.tile(*id).await.is_ok() {
                return false;
            }
        }
        true
    }
    .boxed_local()
}

type Holds = for<'f, 'a> fn(&'f DecoratorFixture<'a>) -> LocalBoxFuture<'f, bool>;

/// One promise.
struct Promise {
    id: &'static str,
    code: CacheKitCode,
    holds: Holds,
}

#[async_trait(?Send)]
impl<'a> Rule<DecoratorFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        RuleId::new(self.id)
    }

    async fn check(&self, fixture: &mut DecoratorFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture).await)
    }
}

impl<'a> Suite<DecoratorFixture<'a>> for DecoratorSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.cache")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<DecoratorFixture<'a>>>> {
        let table: [(&'static str, CacheKitCode, Holds); 4] = [
            ("cache.same-answers", CacheKitCode::Answers, answers),
            ("cache.same-source", CacheKitCode::Source, same_source),
            (
                "cache.forbidden-is-not-written",
                CacheKitCode::Forbidden,
                forbidden,
            ),
            // Last: it leaves the source cut off.
            (
                "cache.stale-needs-offline",
                CacheKitCode::Offline,
                needs_offline,
            ),
        ];
        table
            .into_iter()
            .map(|(id, code, holds)| -> Box<dyn Rule<DecoratorFixture<'a>>> {
                Box::new(Promise { id, code, holds })
            })
            .collect()
    }
}
