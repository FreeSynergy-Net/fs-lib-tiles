//! A leaf section that claims to begin at offset 0, where the header is.
//!
//! Pattern: Specification – only the very first read is the header's.

mod common;

use common::*;
use fs_tiles::{TileCode, TileSource};
use fs_tiles_pmtiles::testutil::{RangeServer, gzip, leaf_at_zero};

#[tokio::test]
async fn a_server_answering_a_later_read_at_zero_with_a_bomb_is_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let bomb = gzip(&vec![0u8; 64 * 1024 * 1024]);
    assert_ne!(
        bomb.len(),
        16384,
        "the server tells the reads apart by their length"
    );
    let file = dir.path().join("zero.pmtiles");
    std::fs::write(&file, leaf_at_zero(bomb.len() as u64)).unwrap();
    let server = RangeServer::start(&file).await.unwrap();
    server.answer_at_zero(bomb);
    let e = lazy(&server.url).tile(id(0, 0, 0)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::TooLarge);
}
