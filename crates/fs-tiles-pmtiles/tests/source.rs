//! A file and a remote archive as tile sources: tiles on demand, and the kit of every tile source.
//!
//! Pattern: Strategy – both are used through the one trait.

mod common;

use std::sync::atomic::Ordering;

use common::*;
use fs_tiles::kit::{Fixture, check_tile_source};
use fs_tiles::{TileCode, TileData, TileLimits, TileSource};
use fs_tiles_pmtiles::testutil::{RangeServer, payload, write_fixture};
use fs_tiles_pmtiles::{ArchivePath, PmtilesArchive};

#[tokio::test]
async fn tiles_come_in_pieces_and_every_source_conforms() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fixture.pmtiles");
    write_fixture(&path, 6).unwrap();
    let server = RangeServer::start(&path).await.unwrap();

    let limits = TileLimits::default();
    let http = PmtilesArchive::open(remote(&server.url), &limits)
        .await
        .unwrap();
    assert_eq!(server.requests.load(Ordering::SeqCst), 1, "header and root");
    let info = http.info().unwrap();
    assert_eq!(
        (info.zooms().min().level(), info.zooms().max().level()),
        (0, 6)
    );
    assert!(info.bounds().is_some());
    let tile = http.tile(id(6, 33, 21)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), payload("MVT-FIXTURE", 6, 33, 21));
    assert_eq!(http.tile(id(7, 0, 0)).await.unwrap(), None);

    let present = TileData::within(payload("MVT-FIXTURE", 1, 0, 0), &limits).unwrap();
    let case = Fixture {
        present: vec![(id(1, 0, 0), present)],
        absent: vec![id(7, 1, 1)],
        limits,
    };
    let local = file(&path).await.unwrap();
    let opened_late = lazy(&server.url);
    let sources: [&dyn TileSource; 3] = [&local, &http, &opened_late];
    for source in sources {
        let report = check_tile_source(source, &case).await;
        assert!(report.is_conformant(), "{:?}", report.failures);
    }
}

#[test]
fn an_archive_path_is_absolute_and_named_for_it() {
    let good = std::env::temp_dir().join("a.PMTiles");
    assert!(ArchivePath::new(good).is_ok());
    for bad in ["a.pmtiles".into(), std::env::temp_dir().join("a.mbtiles")] {
        let e = ArchivePath::new(bad).unwrap_err();
        assert_eq!(e.code(), TileCode::Policy);
    }
}
