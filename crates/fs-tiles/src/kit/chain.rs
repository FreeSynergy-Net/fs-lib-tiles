//! The rules of a chain of sources.
//!
//! Pattern: Strategy – each rule is one promise, tried with probe links of the kit.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use fs_delivery::{LoginNeed, Reach, SecretPlacement, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};
use futures_util::future::{BoxFuture, FutureExt};

use super::TilesKitCode;
use crate::{TileCode, TileData, TileId, TileLimits, TileSource, Zoom};

/// How the chain under test is made from its links.
pub type MakeChain = fn(Vec<Arc<dyn TileSource>>) -> Arc<dyn TileSource>;

/// What the suite runs on.
pub struct ChainFixture {
    /// The chain under test.
    pub make: MakeChain,
}

/// The suite every chain of sources runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChainSuite;

/// Runs [`ChainSuite`] on the chain `make` builds.
pub async fn check_chain(make: MakeChain) -> Report {
    let mut fixture = ChainFixture { make };
    run(&ChainSuite, &mut fixture, &Options::default()).await
}

/// A link that always answers the same and counts the questions.
struct Probe {
    id: SourceId,
    terms: Terms,
    answer: Result<Option<TileData>, TileCode>,
    asked: AtomicUsize,
}

impl Probe {
    fn new(answer: Result<Option<&str>, TileCode>) -> Arc<Self> {
        Self::with_terms(answer, Terms::default())
    }

    fn with_terms(answer: Result<Option<&str>, TileCode>, terms: Terms) -> Arc<Self> {
        let limits = TileLimits::default();
        Arc::new(Self {
            id: SourceId::local("probe").expect("`probe` is a local name"),
            terms,
            answer: answer.map(|t| t.and_then(|t| TileData::within(t, &limits).ok())),
            asked: AtomicUsize::new(0),
        })
    }
}

impl Sourced for Probe {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl TileSource for Probe {
    async fn tile(&self, _id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.answer.clone().map_err(Coded::new)
    }
}

/// The answer of a chain over `links`, as the bytes or the code.
async fn ask(make: MakeChain, links: &[&Arc<Probe>]) -> Result<Option<Vec<u8>>, TileCode> {
    let links = links
        .iter()
        .map(|p| Arc::clone(p) as Arc<dyn TileSource>)
        .collect();
    let id = TileId {
        zoom: Zoom(0),
        x: 0,
        y: 0,
    };
    make(links)
        .tile(id)
        .await
        .map(|t| t.map(|t| t.as_bytes().to_vec()))
        .map_err(|e| e.code())
}

fn first_wins(make: MakeChain) -> BoxFuture<'static, bool> {
    async move {
        let (none, first, second) = (
            Probe::new(Ok(None)),
            Probe::new(Ok(Some("a"))),
            Probe::new(Ok(Some("b"))),
        );
        let answer = ask(make, &[&none, &first, &second]).await;
        answer == Ok(Some(b"a".to_vec())) && second.asked.load(Ordering::SeqCst) == 0
    }
    .boxed()
}

fn refused_stops(make: MakeChain) -> BoxFuture<'static, bool> {
    async move {
        let refusing = Probe::new(Err(TileCode::InvalidTile));
        let after = Probe::new(Ok(Some("a")));
        let answer = ask(make, &[&refusing, &after]).await;
        answer == Err(TileCode::InvalidTile) && after.asked.load(Ordering::SeqCst) == 0
    }
    .boxed()
}

/// A failing link is passed over when a later one has the tile; its failure shows only when nobody has it.
fn failure_only_when_nobody(make: MakeChain) -> BoxFuture<'static, bool> {
    async move {
        let broken = Probe::new(Err(TileCode::Io));
        let other = Probe::new(Err(TileCode::SourceUnavailable));
        let (has, none) = (Probe::new(Ok(Some("a"))), Probe::new(Ok(None)));
        ask(make, &[&broken, &has]).await == Ok(Some(b"a".to_vec()))
            && ask(make, &[&broken, &other, &none]).await == Err(TileCode::Io)
            && ask(make, &[&none]).await == Ok(None)
    }
    .boxed()
}

/// A link keeps its login to itself: the chain claims none and still serves the link's tile.
fn claims_no_login(make: MakeChain) -> BoxFuture<'static, bool> {
    async move {
        let terms = Terms::default().with_login(LoginNeed::Required(SecretPlacement::Bearer));
        let locked = Probe::with_terms(Ok(Some("a")), terms);
        let whole = make(vec![Arc::clone(&locked) as Arc<dyn TileSource>]);
        *whole.terms().login() == LoginNeed::Anonymous
            && ask(make, &[&locked]).await == Ok(Some(b"a".to_vec()))
    }
    .boxed()
}

type Holds = fn(MakeChain) -> BoxFuture<'static, bool>;

/// One promise.
struct Promise {
    id: &'static str,
    code: TilesKitCode,
    holds: Holds,
}

#[async_trait(?Send)]
impl Rule<ChainFixture> for Promise {
    fn id(&self) -> RuleId {
        RuleId::new(self.id)
    }

    async fn check(&self, fixture: &mut ChainFixture, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture.make).await)
    }
}

impl Suite<ChainFixture> for ChainSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.chain")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<ChainFixture>>> {
        let table: [(&'static str, TilesKitCode, Holds); 4] = [
            ("chain.first-wins", TilesKitCode::FirstWins, first_wins),
            ("chain.refused-stops", TilesKitCode::Refused, refused_stops),
            (
                "chain.failure-only-when-nobody",
                TilesKitCode::Failure,
                failure_only_when_nobody,
            ),
            (
                "chain.claims-no-login",
                TilesKitCode::Login,
                claims_no_login,
            ),
        ];
        table
            .into_iter()
            .map(|(id, code, holds)| -> Box<dyn Rule<ChainFixture>> {
                Box::new(Promise { id, code, holds })
            })
            .collect()
    }
}
