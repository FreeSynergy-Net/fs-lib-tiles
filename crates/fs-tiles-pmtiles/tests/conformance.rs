//! Both range reads of this crate run the kit and the hostile archives; mutants prove that the rules can fail.
//!
//! Pattern: Strategy – the same rules on every implementor; each mutant is one broken one.

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use common::*;
use fs_delivery::{ByteRange, Permission, RangeAnswer, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::{Applied, Mutant, MutantId, Options, RuleId, Suite, prove};
use fs_tiles::TileCode;
use fs_tiles_pmtiles::kit::{
    HostileFixture, HostileSuite, RangeReadFixture, RangeReadSuite, Serve, check_range_read,
    hostile,
};
use fs_tiles_pmtiles::testutil::{RangeServer, write_fixture};
use fs_tiles_pmtiles::{ArchivePath, FileRange, RangeRead};
use futures_util::FutureExt;

async fn local(path: PathBuf) -> FileRange {
    let path = ArchivePath::new(path).unwrap();
    FileRange::open(&path, Terms::default()).await.unwrap()
}

/// Writes the archive into its own file of `dir` and opens it.
fn from_file(dir: PathBuf) -> Serve {
    let made = Arc::new(AtomicUsize::new(0));
    Box::new(move |bytes| {
        let path = dir.join(format!("{}.pmtiles", made.fetch_add(1, Ordering::SeqCst)));
        std::fs::write(&path, bytes).unwrap();
        async move { Box::new(local(path).await) as Box<dyn RangeRead> }.boxed_local()
    })
}

/// Serves the archive on the loopback; the server lives as long as the source.
struct Loopback(fs_tiles_pmtiles::HttpRange, #[allow(dead_code)] RangeServer);

impl Sourced for Loopback {
    fn id(&self) -> &SourceId {
        self.0.id()
    }
    fn terms(&self) -> &Terms {
        self.0.terms()
    }
    fn reach(&self) -> Reach {
        self.0.reach()
    }
}

#[async_trait]
impl RangeRead for Loopback {
    async fn read(&self, range: ByteRange) -> Result<RangeAnswer, Coded<TileCode>> {
        self.0.read(range).await
    }
}

fn from_http(dir: PathBuf) -> Serve {
    Box::new(move |bytes| {
        let path = dir.join("served.pmtiles");
        std::fs::write(&path, bytes).unwrap();
        async move {
            let server = RangeServer::start(&path).await.unwrap();
            let range = remote(&server.url);
            Box::new(Loopback(range, server)) as Box<dyn RangeRead>
        }
        .boxed_local()
    })
}

#[tokio::test]
async fn both_range_reads_conform_and_refuse_every_hostile_archive() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.pmtiles");
    write_fixture(&path, 3).unwrap();
    let server = RangeServer::start(&path).await.unwrap();
    let file = local(path).await;
    let http = remote(&server.url);
    let sources: [&dyn RangeRead; 2] = [&file, &http];
    for source in sources {
        let report = check_range_read(source).await;
        assert!(report.is_conformant(), "{:?}", report.failures);
    }
    for serve in [from_file(dir.path().into()), from_http(dir.path().into())] {
        let report = hostile(serve).await;
        assert!(report.is_conformant(), "{:?}", report.failures);
    }
}

/// Reads one byte further on every call, and never says the same twice about its terms.
struct Careless(AtomicUsize, [Terms; 2]);

impl Sourced for Careless {
    fn id(&self) -> &SourceId {
        static ID: std::sync::LazyLock<SourceId> =
            std::sync::LazyLock::new(|| SourceId::local("careless").unwrap());
        &ID
    }
    fn terms(&self) -> &Terms {
        &self.1[self.0.fetch_add(1, Ordering::SeqCst) % 2]
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl RangeRead for Careless {
    async fn read(&self, range: ByteRange) -> Result<RangeAnswer, Coded<TileCode>> {
        let call = self.0.fetch_add(1, Ordering::SeqCst);
        let bytes = vec![u8::try_from(call % 250).unwrap(); 1];
        Ok(RangeAnswer::within(range, bytes, None).unwrap())
    }
}

struct Becomes<F> {
    rules: Vec<RuleId>,
    spoil: fn(&mut F),
}

impl<F> Mutant<F> for Becomes<F> {
    fn id(&self) -> MutantId {
        MutantId::new("pmtiles.careless")
    }
    fn must_fail(&self) -> Vec<RuleId> {
        self.rules.clone()
    }
    fn apply(&self, fixture: &mut F) -> Applied {
        (self.spoil)(fixture);
        Applied::Yes
    }
}

fn careless() -> &'static Careless {
    let open = Terms::new(
        Permission::Allowed,
        Permission::Allowed,
        Permission::Allowed,
    );
    Box::leak(Box::new(Careless(
        AtomicUsize::new(0),
        [Terms::default(), open],
    )))
}

#[tokio::test]
async fn every_range_rule_can_fail() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.pmtiles");
    write_fixture(&path, 1).unwrap();
    let good: &'static FileRange = Box::leak(Box::new(local(path).await));
    let mutants: Vec<Box<dyn Mutant<RangeReadFixture<'static>>>> = vec![Box::new(Becomes {
        rules: RangeReadSuite.rules().iter().map(|r| r.id()).collect(),
        spoil: |f: &mut RangeReadFixture<'static>| f.source = careless(),
    })];
    let fresh = move || Box::new(RangeReadFixture { source: good });
    let report = prove(&RangeReadSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}

/// A source that holds a good archive whatever it was given: nothing is hostile, so nothing is refused.
fn harmless(f: &mut HostileFixture) {
    f.serve = Box::new(|_| {
        async {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("good.pmtiles");
            write_fixture(&path, 0).unwrap();
            Box::new(local(path).await) as Box<dyn RangeRead>
        }
        .boxed_local()
    });
}

#[tokio::test]
async fn every_hostile_rule_can_fail() {
    let mutants: Vec<Box<dyn Mutant<HostileFixture>>> = vec![Box::new(Becomes {
        rules: HostileSuite.rules().iter().map(|r| r.id()).collect(),
        spoil: harmless,
    })];
    let dir = tempfile::tempdir().unwrap();
    let own = dir.path().to_path_buf();
    let fresh = move || {
        Box::new(HostileFixture {
            serve: from_file(own.clone()),
        })
    };
    let report = prove(&HostileSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}
