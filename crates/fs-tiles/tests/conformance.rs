//! Every source of this crate runs the kit; mutants prove that each rule can fail.
//!
//! Pattern: Strategy – the kit rules run on every source; each mutant is one broken strategy.

#![allow(
    deprecated,
    reason = "the tests of the chain keep the old constructor for one release"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use fs_delivery::{Permission, Reach, SourceId, Sourced, Terms};
use fs_kernel_interfaces::Capabilities;
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove};
use fs_tiles::kit::{
    ChainFixture, ChainSuite, Fixture, MakeChain, TileSourceFixture, TileSourceSuite, check_chain,
    check_tile_source,
};
use fs_tiles::{
    MemoryTiles, NoTiles, SourceInfo, TileChain, TileCode, TileData, TileId, TileLimits,
    TileSource, Zoom, ZoomRange,
};

fn zoom(level: u8) -> Zoom {
    Zoom::new(level, &TileLimits::default()).unwrap()
}

fn data(bytes: &[u8]) -> TileData {
    TileData::within(bytes, &TileLimits::default()).unwrap()
}

fn case() -> Fixture {
    Fixture {
        present: vec![(TileId::new(zoom(1), 0, 0).unwrap(), data(b"A"))],
        absent: vec![TileId::new(zoom(1), 1, 1).unwrap()],
        limits: TileLimits::default(),
    }
}

fn memory() -> MemoryTiles {
    let mut tiles = MemoryTiles::new(SourceId::local("mem").unwrap(), Terms::default());
    for (id, tile) in case().present {
        tiles.insert(id, tile);
    }
    tiles
}

fn chain(links: Vec<Arc<dyn TileSource>>) -> Arc<dyn TileSource> {
    Arc::new(TileChain::new(links))
}

#[tokio::test]
async fn every_source_conforms() {
    let nothing = Fixture {
        present: Vec::new(),
        ..case()
    };
    let sources: [(Arc<dyn TileSource>, Fixture); 3] = [
        (Arc::new(memory()), case()),
        (chain(vec![Arc::new(memory())]), case()),
        (Arc::new(NoTiles), nothing),
    ];
    for (source, case) in sources {
        let report = check_tile_source(source.as_ref(), &case).await;
        assert!(report.is_conformant(), "{:?}", report.failures);
    }
    let report = check_chain(chain).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

/// A source with one thing wrong.
#[derive(Clone, Copy, PartialEq)]
enum Flaw {
    Info,
    Silent,
    Flaky,
    Unclean,
}

struct Flawed {
    inner: MemoryTiles,
    flaw: Flaw,
    calls: AtomicUsize,
    terms: [Terms; 2],
}

impl Sourced for Flawed {
    fn id(&self) -> &SourceId {
        self.inner.id()
    }
    fn terms(&self) -> &Terms {
        let turn = self.flaw == Flaw::Unclean && self.calls.fetch_add(1, Ordering::SeqCst) % 2 == 1;
        &self.terms[usize::from(turn)]
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl TileSource for Flawed {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        if self.flaw == Flaw::Flaky && self.calls.fetch_add(1, Ordering::SeqCst) % 3 == 2 {
            return Err(Coded::new(TileCode::Io));
        }
        self.inner.tile(id).await
    }
    fn info(&self) -> Option<SourceInfo> {
        let beyond = Zoom::new(30, &limits_to(31)).unwrap();
        let range = ZoomRange::new(beyond, beyond).unwrap();
        (self.flaw == Flaw::Info).then(|| SourceInfo::new(range, None))
    }
    fn capabilities(&self) -> Capabilities {
        let mut caps = Capabilities::new("flawed");
        if self.flaw != Flaw::Silent {
            caps.supported("tile.read");
        }
        caps
    }
}

fn limits_to(max_zoom: u8) -> TileLimits {
    TileLimits::within_ceilings(fs_tiles::TileLimitValues {
        tile_bytes: 1,
        directory_bytes: 1,
        directory_budget: 1,
        in_flight: 1,
        max_zoom,
    })
    .unwrap()
}

fn flawed(flaw: Flaw) -> &'static dyn TileSource {
    Box::leak(Box::new(Flawed {
        inner: memory(),
        flaw,
        calls: AtomicUsize::new(0),
        terms: [
            Terms::default(),
            Terms::new(
                Permission::Allowed,
                Permission::Allowed,
                Permission::Allowed,
            ),
        ],
    }))
}

struct Becomes<F> {
    rule: &'static str,
    spoil: fn(&mut F),
}

impl<F> Mutant<F> for Becomes<F> {
    fn id(&self) -> MutantId {
        MutantId::new(self.rule)
    }
    fn must_fail(&self) -> Vec<RuleId> {
        vec![RuleId::new(self.rule)]
    }
    fn apply(&self, fixture: &mut F) -> Applied {
        (self.spoil)(fixture);
        Applied::Yes
    }
}

type SourceSpoil = (&'static str, fn(&mut TileSourceFixture<'static>));

#[tokio::test]
async fn every_source_rule_can_fail() {
    let spoils: [SourceSpoil; 7] = [
        ("source.present-is-byte-equal", |f| {
            f.case.present[0].1 = data(b"other");
        }),
        ("source.absent-is-none", |f| {
            f.case.absent = vec![f.case.present[0].0];
        }),
        ("source.answer-within-limit", |f| {
            f.case.limits = limits_to(22);
            let mut big = memory();
            big.insert(f.case.present[0].0, data(b"AA"));
            f.source = Box::leak(Box::new(big));
        }),
        ("source.info-in-range", |f| f.source = flawed(Flaw::Info)),
        ("source.names-tile-read", |f| {
            f.source = flawed(Flaw::Silent);
        }),
        ("source.concurrent-same", |f| f.source = flawed(Flaw::Flaky)),
        ("source.is-sourced", |f| f.source = flawed(Flaw::Unclean)),
    ];
    let mutants: Vec<Box<dyn Mutant<TileSourceFixture<'static>>>> = spoils
        .into_iter()
        .map(
            |(rule, spoil)| -> Box<dyn Mutant<TileSourceFixture<'static>>> {
                Box::new(Becomes { rule, spoil })
            },
        )
        .collect();
    let good: &'static dyn TileSource = Box::leak(Box::new(memory()));
    let fresh = move || {
        Box::new(TileSourceFixture {
            source: good,
            case: case(),
        })
    };
    let report = prove(&TileSourceSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}

type ChainSpoil = (&'static str, fn(&mut ChainFixture));

/// Asks the last link first.
fn backwards(mut links: Vec<Arc<dyn TileSource>>) -> Arc<dyn TileSource> {
    links.reverse();
    chain(links)
}

/// Knows only its first link.
fn first_only(mut links: Vec<Arc<dyn TileSource>>) -> Arc<dyn TileSource> {
    links.truncate(1);
    chain(links)
}

/// A chain that claims the login of its links as its own.
struct Claiming(Arc<dyn TileSource>, Terms);

impl Sourced for Claiming {
    fn id(&self) -> &SourceId {
        self.0.id()
    }
    fn terms(&self) -> &Terms {
        &self.1
    }
    fn reach(&self) -> Reach {
        self.0.reach()
    }
}

#[async_trait]
impl TileSource for Claiming {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        self.0.tile(id).await
    }
}

fn claiming(links: Vec<Arc<dyn TileSource>>) -> Arc<dyn TileSource> {
    let login = links[0].terms().login().clone();
    Arc::new(Claiming(chain(links), Terms::default().with_login(login)))
}

#[tokio::test]
async fn every_chain_rule_can_fail() {
    let spoils: [ChainSpoil; 4] = [
        ("chain.first-wins", |f| f.make = backwards as MakeChain),
        ("chain.refused-stops", |f| f.make = backwards as MakeChain),
        ("chain.failure-only-when-nobody", |f| {
            f.make = first_only as MakeChain;
        }),
        ("chain.claims-no-login", |f| f.make = claiming as MakeChain),
    ];
    let mutants: Vec<Box<dyn Mutant<ChainFixture>>> = spoils
        .into_iter()
        .map(|(rule, spoil)| -> Box<dyn Mutant<ChainFixture>> { Box::new(Becomes { rule, spoil }) })
        .collect();
    let fresh = || Box::new(ChainFixture { make: chain });
    let report = prove(&ChainSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}
