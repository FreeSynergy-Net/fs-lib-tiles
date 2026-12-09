//! A remote archive on the loopback: lying, silent, asked for what cannot be.
//!
//! Pattern: Test Double (fake server) – real range requests, no public server.

mod common;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use common::*;
use fs_tiles::{TileCode, TileLimits, TileSource};
use fs_tiles_pmtiles::testutil::{RangeServer, payload, write_fixture};
use fs_tiles_pmtiles::{OpenTiming, PmtilesArchive, Reopening};

fn timed(url: &str, open: Duration, backoff: Duration) -> impl TileSource + use<> {
    let timing = OpenTiming::within_floors(open, backoff).unwrap();
    Reopening::new(remote(url), TileLimits::default(), timing)
}

#[tokio::test]
async fn a_tile_above_the_limit_reaches_no_server() {
    let dir = tempfile::tempdir().unwrap();
    let server = served(dir.path(), "T").await;
    let e = lazy(&server.url).tile(beyond()).await.unwrap_err();
    assert_eq!(e.code(), TileCode::InvalidTile);
    assert_eq!(server.requests.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_server_sending_more_than_asked_is_cut_off() {
    let dir = tempfile::tempdir().unwrap();
    let server = served(dir.path(), "P").await;
    server.pad_answers(1024 * 1024);
    let open = PmtilesArchive::open(remote(&server.url), &TileLimits::default()).await;
    assert_eq!(open.err().unwrap().code(), TileCode::TooLarge);
}

#[tokio::test]
async fn an_archive_of_pictures_is_not_served() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("png.pmtiles");
    write_fixture(&file, 1).unwrap();
    let mut bytes = std::fs::read(&file).unwrap();
    bytes[99] = PNG;
    std::fs::write(&file, bytes).unwrap();
    let server = RangeServer::start(&file).await.unwrap();
    let e = lazy(&server.url).tile(id(0, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::ArchiveKind);
}

#[tokio::test]
async fn a_silent_host_makes_only_the_first_wait() {
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/map.pmtiles", silent.local_addr().unwrap());
    let source = timed(&url, Duration::from_millis(200), Duration::from_secs(60));
    let began = Instant::now();
    assert!(source.tile(id(0, 0, 0)).await.is_err());
    assert!(began.elapsed() < Duration::from_secs(3));
    let began = Instant::now();
    let e = source.tile(id(1, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::SourceUnavailable);
    assert!(began.elapsed() < Duration::from_millis(100));
}

#[tokio::test]
async fn a_failed_open_is_remembered_and_then_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let server = served(dir.path(), "R").await;
    server.pad_answers(1);
    let source = timed(&server.url, Duration::from_secs(5), Duration::from_secs(1));
    assert!(source.tile(id(0, 0, 0)).await.is_err());
    let asked = server.requests.load(Ordering::SeqCst);
    server.pad_answers(0);
    assert!(source.tile(id(0, 0, 0)).await.is_err());
    assert_eq!(server.requests.load(Ordering::SeqCst), asked);
    std::thread::sleep(Duration::from_millis(1100));
    let tile = source.tile(id(0, 0, 0)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), payload("R", 0, 0, 0));
}

#[test]
fn the_timing_keeps_its_floors_and_ships_its_default() {
    let second = Duration::from_secs(1);
    for (open, backoff) in [
        (Duration::ZERO, second),
        (Duration::from_secs(61), second),
        (second, Duration::from_millis(999)),
    ] {
        let e = OpenTiming::within_floors(open, backoff).unwrap_err();
        assert_eq!(e.code(), TileCode::Policy);
    }
    let shipped = OpenTiming::default();
    assert_eq!(shipped.open(), Duration::from_secs(8));
    assert_eq!(shipped.backoff(), Duration::from_secs(30));
    let text = include_str!("../catalog/settings.toml");
    fs_settings::CatalogFile::parse(text, "fs-tiles-pmtiles").unwrap();
}
