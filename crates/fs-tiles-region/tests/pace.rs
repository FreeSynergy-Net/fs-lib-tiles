//! The rate of the terms paces download and estimate.
//!
//! Pattern: Specification – each test is one promise, under paused time.

use std::sync::Arc;
use std::time::Duration;

use fs_delivery::{Permission, Rate, SourceId, Terms};
use fs_geo::{Bounds, Latitude, Longitude};
use fs_tiles::{
    Coverage, MemoryTiles, RegionName, TileCount, TileData, TileLimits, Zoom, ZoomRange,
};
use fs_tiles_pmtiles::ArchivePath;
use fs_tiles_region::{
    Carry, Progress, ProgressObserver, RegionDownload, RegionLimits, RegionOrder, SampleSize,
};
use tokio::time::Instant;

struct On;

impl ProgressObserver for On {
    fn progressed(&mut self, _: &Progress) -> Carry {
        Carry::On
    }
}

/// Three tiles, one per level, from a source with these terms.
fn three(terms: Terms) -> RegionDownload {
    let limits = TileLimits::default();
    let zoom = |level| Zoom::new(level, &limits).unwrap();
    let longitude = |d| Longitude::new(d).unwrap();
    let latitude = |d| Latitude::new(d).unwrap();
    let bounds = Bounds::new(longitude(1.0), latitude(1.0), longitude(2.0), latitude(2.0)).unwrap();
    let area = Coverage::new(&bounds, ZoomRange::new(zoom(0), zoom(2)).unwrap());
    assert_eq!(area.count(), TileCount::new(3));
    let mut source = MemoryTiles::new(SourceId::local("paced").unwrap(), terms);
    for id in area.tiles() {
        source.insert(id, TileData::within(b"tile".to_vec(), &limits).unwrap());
    }
    let order = RegionOrder::new(RegionName::new("pace").unwrap(), area);
    let limits = RegionLimits::within_ceilings(TileCount::new(10), &limits).unwrap();
    RegionDownload::new(Arc::new(source), order, limits).unwrap()
}

fn allowed() -> Terms {
    Terms::new(
        Permission::Allowed,
        Permission::Allowed,
        Permission::Allowed,
    )
}

/// How long the download and then the estimate of three tiles take.
async fn took(terms: Terms) -> (Duration, Duration) {
    let download = three(terms);
    let dir = tempfile::tempdir().unwrap();
    let target = ArchivePath::new(dir.path().join("p.pmtiles")).unwrap();
    let start = Instant::now();
    download.download(&target, &mut On).await.unwrap();
    let loaded = start.elapsed();
    let start = Instant::now();
    download.estimate(SampleSize::new(3)).await.unwrap();
    (loaded, start.elapsed())
}

#[tokio::test(start_paused = true)]
async fn a_rate_of_the_terms_paces_every_request() {
    let second = Duration::from_secs(1);
    let rate = Rate::new(2, second).unwrap();
    let (loaded, estimated) = took(allowed().with_rate(rate)).await;
    assert!(loaded >= second, "{loaded:?}");
    assert!(estimated >= second, "{estimated:?}");
}

#[tokio::test(start_paused = true)]
async fn without_a_rate_there_is_no_pause() {
    assert_eq!(took(allowed()).await, (Duration::ZERO, Duration::ZERO));
}
