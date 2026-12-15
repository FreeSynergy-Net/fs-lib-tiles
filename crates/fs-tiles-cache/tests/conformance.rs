//! The cached source runs the kit of a tile source and the kit of the Decorator; mutants show the latter can fail.
//!
//! Pattern: Specification – each test is one run of a kit.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use fs_delivery::{Permission, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_tiles::kit::{Fixture, check_tile_source};
use fs_tiles::{MemoryTiles, TileCode, TileData, TileId, TileLimits, TileSource, Zoom};
use fs_tiles_cache::kit::{Outage, check_decorator};
use fs_tiles_cache::{CacheLimits, CachePlace, Cached, TileStore};

fn id(x: u32) -> TileId {
    TileId::new(Zoom::new(2, &TileLimits::default()).unwrap(), x, 0).unwrap()
}

fn case() -> Fixture {
    let data = TileData::within(&b"tile"[..], &TileLimits::default()).unwrap();
    Fixture {
        present: vec![(id(0), data)],
        absent: vec![id(1)],
        limits: TileLimits::default(),
    }
}

fn memory(cache: Permission) -> MemoryTiles {
    let terms = Terms::new(cache, Permission::Forbidden, Permission::Forbidden);
    let mut source = MemoryTiles::new(SourceId::local("memory").unwrap(), terms);
    for (id, data) in case().present {
        source.insert(id, data);
    }
    source
}

/// Memory tiles that can be cut off.
struct Switched {
    inner: MemoryTiles,
    away: Arc<AtomicBool>,
}

impl Switched {
    fn there(&self) -> Result<(), Coded<TileCode>> {
        if self.away.load(Ordering::SeqCst) {
            return Err(Coded::new(TileCode::SourceUnavailable));
        }
        Ok(())
    }
}

impl Sourced for Switched {
    fn id(&self) -> &SourceId {
        self.inner.id()
    }
    fn terms(&self) -> &Terms {
        self.inner.terms()
    }
    fn reach(&self) -> Reach {
        self.inner.reach()
    }
}

#[async_trait]
impl TileSource for Switched {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        self.there()?;
        self.inner.tile(id).await
    }
    fn info(&self) -> Option<fs_tiles::SourceInfo> {
        self.inner.info()
    }
    async fn refresh(&self) -> Result<(), Coded<TileCode>> {
        self.there()
    }
}

struct Cut(Arc<AtomicBool>);

impl Outage for Cut {
    fn begin(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

fn switched(cache: Permission) -> (Switched, Cut) {
    let away = Arc::new(AtomicBool::new(false));
    let source = Switched {
        inner: memory(cache),
        away: away.clone(),
    };
    (source, Cut(away))
}

fn store(dir: &std::path::Path) -> Arc<TileStore> {
    let place = CachePlace::new(dir.join("cache")).unwrap();
    Arc::new(TileStore::open(place, CacheLimits::default(), &TileLimits::default()).unwrap())
}

#[tokio::test]
async fn the_cached_source_keeps_every_promise() {
    for (permission, entries) in [(Permission::Allowed, 1), (Permission::Forbidden, 0)] {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let (source, cut) = switched(permission);
        let cached = Cached::new(source, store.clone());
        let report = check_tile_source(&cached, &case()).await;
        assert!(report.is_conformant(), "{report:?}");
        let report = check_decorator(&memory(permission), &cached, &case(), &store, &cut).await;
        assert!(report.is_conformant(), "{report:?}");
        assert_eq!(store.stats().entries(), entries);
    }
}

#[tokio::test]
async fn a_decorator_that_loses_tiles_fails() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let like = memory(Permission::Allowed);
    let empty = MemoryTiles::new(like.id().clone(), like.terms().clone());
    let (_, cut) = switched(Permission::Allowed);
    let inner = memory(Permission::Allowed);
    let report = check_decorator(&inner, &empty, &case(), &store, &cut).await;
    assert!(!report.is_conformant());
}

#[tokio::test]
async fn a_decorator_that_writes_what_is_forbidden_fails() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // A cache that believes it may, in front of a source that says it may not.
    let (source, cut) = switched(Permission::Allowed);
    let cached = Cached::new(source, store.clone());
    let inner = memory(Permission::Forbidden);
    let report = check_decorator(&inner, &cached, &case(), &store, &cut).await;
    assert!(!report.is_conformant());
}

#[tokio::test]
async fn a_decorator_that_answers_for_a_source_that_is_away_fails() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // The outage never reaches what answers: as if the copy stood in.
    let (_, cut) = switched(Permission::Allowed);
    let inner = memory(Permission::Allowed);
    let report = check_decorator(&inner, &inner, &case(), &store, &cut).await;
    assert!(!report.is_conformant());
}
