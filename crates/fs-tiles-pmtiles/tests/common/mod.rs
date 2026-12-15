//! What the tests of this crate share.
//!
//! Pattern: Builder (test data) – sources over a crafted file or the loopback server.

// Each test binary uses its own part.
#![allow(dead_code)]

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use fs_delivery::{HttpReach, RemoteAddress, RemoteRules, Terms, UserAgent};
use fs_kernel_types::coded::Coded;
use fs_tiles::{TileCode, TileId, TileLimitValues, TileLimits, Zoom};
use fs_tiles_pmtiles::testutil::{RangeServer, write_labelled};
use fs_tiles_pmtiles::{ArchivePath, FileRange, HttpRange, OpenTiming, PmtilesArchive, Reopening};

pub const UA: &str = "FreeSynergy-Maps-test/0.2 (+https://freesynergy.example)";
// As numbered in the PMTiles header.
pub const NONE: u8 = 1;
pub const GZIP: u8 = 2;
pub const BROTLI: u8 = 3;
pub const ZSTD: u8 = 4;
pub const MVT: u8 = 1;
pub const PNG: u8 = 2;

pub fn id(z: u8, x: u32, y: u32) -> TileId {
    TileId::new(Zoom::new(z, &TileLimits::default()).unwrap(), x, y).unwrap()
}

/// A tile above the default zoom limit, made under a looser one.
pub fn beyond() -> TileId {
    let looser = TileLimits::within_ceilings(TileLimitValues {
        tile_bytes: 1,
        directory_bytes: 1,
        directory_budget: 1,
        in_flight: 1,
        max_zoom: 31,
    })
    .unwrap();
    TileId::new(Zoom::new(23, &looser).unwrap(), 0, 0).unwrap()
}

pub async fn file(path: &Path) -> Result<PmtilesArchive<FileRange>, Coded<TileCode>> {
    let path = ArchivePath::new(path).unwrap();
    let read = FileRange::open(&path, Terms::default()).await?;
    PmtilesArchive::open(read, &TileLimits::default()).await
}

/// The archive `bytes`, as a file in `dir`.
pub async fn crafted(
    dir: &Path,
    bytes: &[u8],
) -> Result<PmtilesArchive<FileRange>, Coded<TileCode>> {
    // A name of its own: Windows does not overwrite a file an archive still holds open.
    static NUMBER: AtomicU32 = AtomicU32::new(0);
    let number = NUMBER.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!("crafted-{number}.pmtiles"));
    std::fs::write(&path, bytes).unwrap();
    file(&path).await
}

pub fn remote(url: &str) -> HttpRange {
    let rules = RemoteRules::default();
    let agent = UserAgent::parse(UA, &rules).unwrap();
    let reach = HttpReach::new(&rules, &agent).unwrap();
    let address = RemoteAddress::parse(url, &rules).unwrap();
    HttpRange::new(address, &reach, Terms::default(), None)
}

pub fn lazy(url: &str) -> Reopening<HttpRange> {
    Reopening::new(remote(url), TileLimits::default(), OpenTiming::default())
}

pub async fn served(dir: &Path, label: &str) -> RangeServer {
    let file = dir.join(format!("{label}.pmtiles"));
    write_labelled(&file, 2, label).unwrap();
    RangeServer::start(&file).await.unwrap()
}
