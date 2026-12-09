//! Archives that lie: bounded memory, and what is not MVT is refused at open.
//!
//! Pattern: Specification – one hostile archive per rule.

mod common;

use common::*;
use fs_tiles::{TileCode, TileSource};
use fs_tiles_pmtiles::testutil::{
    archive, big_directory, brotli, directory, gzip, leaf_at_zero, write_fixture,
};

const LARGEST_TILE: usize = 8 * 1024 * 1024;

#[tokio::test]
async fn a_tile_stops_at_the_limit_however_small_it_is_compressed() {
    let dir = tempfile::tempdir().unwrap();
    let with_tile = |bytes: usize| {
        let tile = gzip(&vec![0u8; bytes]);
        let root = directory(1, tile.len() as u64);
        archive([NONE, GZIP, MVT], &root, &[], &tile, tile.len() as u64)
    };
    let bomb = with_tile(LARGEST_TILE + 1);
    assert!(bomb.len() < 1024 * 1024);
    let source = crafted(dir.path(), &bomb).await.unwrap();
    let e = source.tile(id(0, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::TooLarge);

    let source = crafted(dir.path(), &with_tile(LARGEST_TILE)).await.unwrap();
    let tile = source.tile(id(0, 0, 0)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes().len(), LARGEST_TILE);
}

#[tokio::test]
async fn an_entry_claiming_a_gigabyte_is_never_read() {
    let dir = tempfile::tempdir().unwrap();
    let gigabyte = 1u64 << 30;
    let root = directory(1, gigabyte);
    let bytes = archive([NONE, NONE, MVT], &root, &[], b"x", gigabyte);
    let source = crafted(dir.path(), &bytes).await.unwrap();
    let e = source.tile(id(0, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::TooLarge);
}

#[tokio::test]
async fn a_leaf_directory_stops_at_its_limit() {
    let dir = tempfile::tempdir().unwrap();
    let leaf = gzip(&vec![0u8; 100 << 20]);
    let root = gzip(&directory(0, leaf.len() as u64));
    let bytes = archive([GZIP, NONE, MVT], &root, &leaf, b"x", 1);
    let source = crafted(dir.path(), &bytes).await.unwrap();
    let e = source.tile(id(0, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::TooLarge);
}

#[tokio::test]
async fn a_root_directory_stops_at_its_limit() {
    let dir = tempfile::tempdir().unwrap();
    let root = brotli(&vec![0u8; 8 * 1024 * 1024]);
    assert!(root.len() < 16 * 1024);
    let bytes = archive([BROTLI, NONE, MVT], &root, &[], b"x", 1);
    let e = crafted(dir.path(), &bytes).await.err().unwrap();
    assert_eq!(e.code(), TileCode::TooLarge);
}

#[tokio::test]
async fn a_directory_at_the_limit_is_read_and_one_over_it_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let limit = 4 * 1024 * 1024;
    let with_leaf = |raw: Vec<u8>| {
        let leaf = gzip(&raw);
        let root = gzip(&directory(0, leaf.len() as u64));
        archive([GZIP, NONE, MVT], &root, &leaf, b"reached", 7)
    };
    let source = crafted(dir.path(), &with_leaf(big_directory(limit)))
        .await
        .unwrap();
    let tile = source.tile(id(0, 0, 0)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), b"reached");
    let source = crafted(dir.path(), &with_leaf(big_directory(limit + 8)))
        .await
        .unwrap();
    let e = source.tile(id(0, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::TooLarge);
}

#[tokio::test]
async fn brotli_tiles_come_out_uncompressed() {
    let dir = tempfile::tempdir().unwrap();
    let tile = brotli(b"an MVT tile");
    let root = brotli(&directory(1, tile.len() as u64));
    let bytes = archive([BROTLI, BROTLI, MVT], &root, &[], &tile, tile.len() as u64);
    let source = crafted(dir.path(), &bytes).await.unwrap();
    let got = source.tile(id(0, 0, 0)).await.unwrap().unwrap();
    assert_eq!(got.as_bytes(), b"an MVT tile");
}

#[tokio::test]
async fn only_mvt_in_a_compression_we_read_opens() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("good.pmtiles");
    write_fixture(&good, 1).unwrap();
    let fixture = std::fs::read(&good).unwrap();
    assert!(file(&good).await.is_ok());
    // Byte 97: compression of the directories, 98: of the tiles, 99: the tile type.
    for (at, value, code) in [
        (99, PNG, TileCode::ArchiveKind),
        (99, 0, TileCode::ArchiveKind),
        (98, ZSTD, TileCode::ArchiveCompression),
        (98, 0, TileCode::ArchiveCompression),
        (97, ZSTD, TileCode::ArchiveCompression),
    ] {
        let mut bytes = fixture.clone();
        bytes[at] = value;
        let e = crafted(dir.path(), &bytes).await.err().unwrap();
        assert_eq!(e.code(), code, "byte {at} = {value}");
    }
}

#[tokio::test]
async fn in_a_local_file_offset_0_can_only_be_the_header() {
    let dir = tempfile::tempdir().unwrap();
    let source = crafted(dir.path(), &leaf_at_zero(64)).await.unwrap();
    // The same bytes as the first read, so no bomb: they are no gzip, and that is all it comes to.
    let e = source.tile(id(0, 0, 0)).await.unwrap_err();
    assert_ne!(e.code(), TileCode::TooLarge);
}
