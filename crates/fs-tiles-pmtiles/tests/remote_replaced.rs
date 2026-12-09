//! A remote archive replaced while it is in use, on the loopback.
//!
//! Pattern: Test Double (fake server) – it swaps the file and its `ETag`.

mod common;

use std::sync::atomic::Ordering;

use common::*;
use fs_tiles::TileSource;
use fs_tiles_pmtiles::testutil::{RangeServer, archive, directory, gzip, payload, write_labelled};

#[tokio::test]
async fn a_replaced_archive_of_another_layout_is_opened_again() {
    let dir = tempfile::tempdir().unwrap();
    let server = served(dir.path(), "OLD").await;
    let source = lazy(&server.url);
    source.tile(id(0, 0, 0)).await.unwrap().unwrap();

    // Larger, with other bytes at every offset: they must not reach the decompression.
    let larger = dir.path().join("larger.pmtiles");
    write_labelled(&larger, 4, "LARGER").unwrap();
    server.replace_archive(&larger, "larger").unwrap();
    let before = server.requests.load(Ordering::SeqCst);
    let tile = source.tile(id(2, 1, 1)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), payload("LARGER", 2, 1, 1));
    let used = server.requests.load(Ordering::SeqCst) - before;
    assert!(
        used <= 3,
        "{used} requests: one stale read, one open, one tile"
    );

    // Smaller, and the tile lies past its end: 416, and there the archive has no such tile.
    let tiny = dir.path().join("tiny.pmtiles");
    write_labelled(&tiny, 0, "TINY").unwrap();
    server.replace_archive(&tiny, "tiny").unwrap();
    assert_eq!(source.tile(id(4, 15, 15)).await.unwrap(), None);
    let tile = source.tile(id(0, 0, 0)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), payload("TINY", 0, 0, 0));
    assert_eq!(source.version().unwrap().as_wire(), "\"tiny\"");
}

#[tokio::test]
async fn a_leaf_directory_of_another_version_is_not_taken_for_a_broken_one() {
    let dir = tempfile::tempdir().unwrap();
    let old_tile = b"old tile";
    let leaf = gzip(&directory(1, old_tile.len() as u64));
    let root = gzip(&directory(0, leaf.len() as u64));
    let old = dir.path().join("old.pmtiles");
    let bytes = archive([GZIP, NONE, MVT], &root, &leaf, old_tile, 8);
    std::fs::write(&old, bytes).unwrap();
    let server = RangeServer::start(&old).await.unwrap();
    let source = lazy(&server.url);
    source.refresh().await.unwrap();

    // Where the leaf was there are now plain bytes, no gzip: only the version can say why.
    let new_tile = vec![b'n'; 1024];
    let root = gzip(&directory(1, 1024));
    let new = dir.path().join("new.pmtiles");
    let bytes = archive([GZIP, NONE, MVT], &root, &[], &new_tile, 1024);
    std::fs::write(&new, bytes).unwrap();
    server.replace_archive(&new, "new").unwrap();
    let tile = source.tile(id(0, 0, 0)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), new_tile);
}
