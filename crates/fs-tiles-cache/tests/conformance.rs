//! The cached source runs the kit of a tile source and the kit of the Decorator; mutants show the latter can fail.
//!
//! Pattern: Specification – each test is one run of a kit.

use std::sync::Arc;

use fs_delivery::{Permission, SourceId, Sourced, Terms};
use fs_tiles::kit::{Fixture, check_tile_source};
use fs_tiles::{MemoryTiles, TileData, TileId, TileLimits, Zoom};
use fs_tiles_cache::kit::check_decorator;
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

fn store(dir: &std::path::Path) -> Arc<TileStore> {
    let place = CachePlace::new(dir).unwrap();
    Arc::new(TileStore::open(place, CacheLimits::default()).unwrap())
}

#[tokio::test]
async fn the_cached_source_keeps_every_promise() {
    for (permission, entries) in [(Permission::Allowed, 1), (Permission::Forbidden, 0)] {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let cached = Cached::new(memory(permission), store.clone());
        let report = check_decorator(&memory(permission), &cached, &case(), &store).await;
        assert!(report.is_conformant(), "{report:?}");
        let report = check_tile_source(&cached, &case()).await;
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
    let report = check_decorator(&memory(Permission::Allowed), &empty, &case(), &store).await;
    assert!(!report.is_conformant());
}

#[tokio::test]
async fn a_decorator_that_writes_what_is_forbidden_fails() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // A cache that believes it may, in front of a source that says it may not.
    let cached = Cached::new(memory(Permission::Allowed), store.clone());
    let report = check_decorator(&memory(Permission::Forbidden), &cached, &case(), &store).await;
    assert!(!report.is_conformant());
}
