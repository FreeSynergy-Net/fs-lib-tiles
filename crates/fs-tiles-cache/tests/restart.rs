//! A remote archive on the loopback behind the cache, across a restart without the server.
//!
//! Pattern: Test Double (fake server) – real range requests, no public server.

use std::sync::Arc;

use fs_delivery::{HttpReach, Permission, RemoteAddress, RemoteRules, Terms, UserAgent};
use fs_tiles::{TileId, TileLimits, TileSource, Zoom};
use fs_tiles_cache::{CacheLimits, CachePlace, Cached, TileStore};
use fs_tiles_pmtiles::testutil::{RangeServer, payload, write_fixture};
use fs_tiles_pmtiles::{HttpRange, OpenTiming, Reopening};

fn cached(url: &str, cache: &std::path::Path) -> Cached<Reopening<HttpRange>> {
    let rules = RemoteRules::default();
    let agent = UserAgent::parse(
        "FreeSynergy-Maps-test/0.2 (+https://freesynergy.example)",
        &rules,
    )
    .unwrap();
    let reach = HttpReach::new(&rules, &agent).unwrap();
    let address = RemoteAddress::parse(url, &rules).unwrap();
    let terms = Terms::new(
        Permission::Allowed,
        Permission::Allowed,
        Permission::Forbidden,
    );
    let range = HttpRange::new(address, &reach, terms, None);
    let source = Reopening::new(range, TileLimits::default(), OpenTiming::default());
    let place = CachePlace::new(cache).unwrap();
    let store = TileStore::open(place, CacheLimits::default(), &TileLimits::default()).unwrap();
    Cached::new(source, Arc::new(store))
}

fn id(z: u8) -> TileId {
    TileId::new(Zoom::new(z, &TileLimits::default()).unwrap(), 0, 0).unwrap()
}

#[tokio::test]
async fn after_the_archive_is_gone_the_cache_still_answers_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache");
    let archive = dir.path().join("remote.pmtiles");
    write_fixture(&archive, 2).unwrap();
    let server = RangeServer::start(&archive).await.unwrap();
    let url = server.url.clone();
    let expected = payload("MVT-FIXTURE", 1, 0, 0);

    let online = cached(&url, &cache);
    let tile = online.tile(id(1)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), expected);
    drop(online);
    drop(server);

    let offline = cached(&url, &cache);
    let tile = offline.tile(id(1)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), expected);
    assert!(offline.tile(id(2)).await.is_err());
}
