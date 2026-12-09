//! Region download: terms, limits, estimate, a round trip through the package, cancel, clamping, the writer's rules.
//!
//! Pattern: Specification – each test is one promise.

use std::path::Path;
use std::sync::Arc;

use fs_delivery::{Attribution, Permission, SourceId, Terms};
use fs_geo::{Bounds, Latitude, Longitude};
use fs_tiles::{
    Coverage, MemoryTiles, RegionName, TileCode, TileCount, TileData, TileId, TileLimits,
    TileSource, Zoom, ZoomRange,
};
use fs_tiles_pmtiles::{
    ArchiveAbout, ArchivePath, FileRange, PmtilesArchive, PmtilesWriter, TileCompression,
};
use fs_tiles_region::{
    Carry, Progress, ProgressObserver, RegionDownload, RegionLimits, RegionOrder, SampleSize,
};

fn zoom(level: u8) -> Zoom {
    Zoom::new(level, &TileLimits::default()).unwrap()
}

fn coverage(west: f64, south: f64, east: f64, north: f64, low: u8, high: u8) -> Coverage {
    let longitude = |d| Longitude::new(d).unwrap();
    let latitude = |d| Latitude::new(d).unwrap();
    let bounds = Bounds::new(
        longitude(west),
        latitude(south),
        longitude(east),
        latitude(north),
    )
    .unwrap();
    Coverage::new(&bounds, ZoomRange::new(zoom(low), zoom(high)).unwrap())
}

fn world(low: u8, high: u8) -> Coverage {
    coverage(-180.0, -85.0, 180.0, 85.0, low, high)
}

fn tile_of(id: TileId) -> TileData {
    let text = format!(
        "{}/{}/{} {}",
        id.zoom().level(),
        id.x(),
        id.y(),
        "x".repeat(20)
    );
    TileData::within(text.into_bytes(), &TileLimits::default()).unwrap()
}

fn terms(offline: Permission, prefetch: Permission) -> Terms {
    Terms::new(Permission::Allowed, offline, prefetch)
}

/// Every tile of the world up to zoom 4.
fn full(terms: Terms) -> MemoryTiles {
    let mut memory = MemoryTiles::new(SourceId::local("full").unwrap(), terms);
    for id in world(0, 4).tiles() {
        memory.insert(id, tile_of(id));
    }
    memory
}

fn open_source() -> Arc<MemoryTiles> {
    Arc::new(full(terms(Permission::Allowed, Permission::Allowed)))
}

fn order(coverage: Coverage) -> RegionOrder {
    RegionOrder::new(RegionName::new("test").unwrap(), coverage)
        .with_attribution(Attribution::new("© OpenStreetMap contributors").unwrap())
}

fn limits(most: u64) -> RegionLimits {
    RegionLimits::within_ceilings(TileCount::new(most), &TileLimits::default()).unwrap()
}

fn download(coverage: Coverage) -> RegionDownload {
    RegionDownload::new(open_source(), order(coverage), limits(1000)).unwrap()
}

fn target(dir: &Path) -> ArchivePath {
    ArchivePath::new(dir.join("r.pmtiles")).unwrap()
}

fn files(dir: &Path) -> usize {
    std::fs::read_dir(dir).unwrap().count()
}

/// Goes on until `stop_after` tiles.
struct Until {
    stop_after: u64,
    seen: u64,
}

impl ProgressObserver for Until {
    fn progressed(&mut self, progress: &Progress) -> Carry {
        self.seen += 1;
        assert_eq!(progress.done().get(), self.seen);
        if self.seen < self.stop_after {
            Carry::On
        } else {
            Carry::Stop
        }
    }
}

fn all() -> Until {
    Until {
        stop_after: u64::MAX,
        seen: 0,
    }
}

#[test]
fn terms_without_prefetch_or_offline_are_refused() {
    use Permission::{Allowed, Forbidden};
    for (offline, prefetch) in [(Forbidden, Allowed), (Allowed, Forbidden)] {
        let source = Arc::new(full(terms(offline, prefetch)));
        let e = RegionDownload::new(source, order(world(0, 1)), limits(1000));
        assert_eq!(e.err().map(|e| e.code()), Some(TileCode::TermsForbid));
    }
}

#[test]
fn an_area_over_the_limit_is_refused() {
    let new = |most| RegionDownload::new(open_source(), order(world(0, 3)), limits(most));
    assert!(new(85).is_ok());
    let e = new(84).err().map(|e| e.code());
    assert_eq!(e, Some(TileCode::TooManyTiles));
}

#[tokio::test]
async fn estimate_counts_and_samples() {
    let download = download(world(0, 3));
    let counted = download.estimate(SampleSize::default()).await.unwrap();
    assert_eq!(counted.tiles(), TileCount::new(85));
    assert_eq!(counted.sampled(), SampleSize::new(0));
    let measured = download.estimate(SampleSize::new(10)).await.unwrap();
    assert_eq!(measured.sampled(), SampleSize::new(10));
    assert!(measured.average().bytes() > 20);
    assert_eq!(measured.size().bytes(), measured.average().bytes() * 85);
}

#[tokio::test]
async fn every_tile_of_the_area_is_in_the_package() {
    let dir = tempfile::tempdir().unwrap();
    let area = coverage(0.0, 0.0, 90.0, 60.0, 1, 4);
    let mut observer = all();
    let report = download(area)
        .download(&target(dir.path()), &mut observer)
        .await
        .unwrap();
    assert_eq!(observer.seen, area.count().get());
    assert_eq!(
        (report.written(), report.missing()),
        (area.count(), TileCount::new(0))
    );
    assert_eq!(files(dir.path()), 1);

    let read = FileRange::open(&target(dir.path()), Terms::default())
        .await
        .unwrap();
    let local = PmtilesArchive::open(read, &TileLimits::default())
        .await
        .unwrap();
    let info = local.info().unwrap();
    assert_eq!((info.zooms().min(), info.zooms().max()), (zoom(1), zoom(4)));
    for id in area.tiles() {
        assert_eq!(local.tile(id).await.unwrap(), Some(tile_of(id)), "{id:?}");
    }
    let outside = TileId::new(zoom(3), 0, 7).unwrap();
    assert_eq!(local.tile(outside).await.unwrap(), None);
}

#[tokio::test]
async fn stopping_and_a_source_without_a_tile_leave_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut observer = Until {
        stop_after: 5,
        seen: 0,
    };
    let e = download(world(0, 3))
        .download(&target(dir.path()), &mut observer)
        .await
        .unwrap_err();
    assert_eq!(e.code(), TileCode::Cancelled);
    assert_eq!(files(dir.path()), 0);

    let allowed = terms(Permission::Allowed, Permission::Allowed);
    let none = MemoryTiles::new(SourceId::local("none").unwrap(), allowed);
    let empty = RegionDownload::new(Arc::new(none), order(world(1, 1)), limits(10)).unwrap();
    let e = empty
        .download(&target(dir.path()), &mut all())
        .await
        .unwrap_err();
    assert_eq!(e.code(), TileCode::Empty);
    assert_eq!(files(dir.path()), 0);
}

#[tokio::test]
async fn a_file_that_is_there_is_never_replaced() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("r.pmtiles"), "mine").unwrap();
    let e = download(world(0, 1))
        .download(&target(dir.path()), &mut all())
        .await
        .unwrap_err();
    assert_eq!(e.code(), TileCode::Io);
    let kept = std::fs::read(dir.path().join("r.pmtiles")).unwrap();
    assert_eq!((kept.as_slice(), files(dir.path())), (&b"mine"[..], 1));
}

#[tokio::test]
async fn the_credit_of_the_source_wins_over_the_orders() {
    let dir = tempfile::tempdir().unwrap();
    let credit = Attribution::new("source credit").unwrap();
    let allowed = terms(Permission::Allowed, Permission::Allowed).with_attribution(credit);
    let source = Arc::new(full(allowed));
    RegionDownload::new(source, order(world(0, 1)), limits(10))
        .unwrap()
        .download(&target(dir.path()), &mut all())
        .await
        .unwrap();
    let written = pmtiles::AsyncPmTilesReader::new_with_path(dir.path().join("r.pmtiles")).await;
    let metadata = written.unwrap().get_metadata().await.unwrap();
    assert!(
        metadata.contains(r#""attribution":"source credit""#),
        "{metadata}"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn the_package_is_its_owners_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    download(world(0, 1))
        .download(&target(dir.path()), &mut all())
        .await
        .unwrap();
    let package = std::fs::metadata(dir.path().join("r.pmtiles")).unwrap();
    assert_eq!(package.permissions().mode() & 0o077, 0);
}

#[test]
fn the_writer_takes_tiles_in_order_inside_its_area_and_within_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let area = coverage(1.0, 1.0, 90.0, 60.0, 1, 3);
    let about = ArchiveAbout::new(RegionName::new("w").unwrap(), area)
        .with_compression(TileCompression::Brotli);
    let limits = TileLimits::default();
    let mut writer = PmtilesWriter::create(&target(dir.path()), about, &limits).unwrap();
    let ids: Vec<TileId> = area.tiles().collect();
    writer.add(ids[1], &tile_of(ids[1])).unwrap();
    for (id, code) in [
        (ids[1], TileCode::OutOfOrder),
        (ids[0], TileCode::OutOfOrder),
        (
            TileId::new(zoom(3), 0, 7).unwrap(),
            TileCode::OutsideCoverage,
        ),
        (
            TileId::new(zoom(4), 0, 0).unwrap(),
            TileCode::OutsideCoverage,
        ),
    ] {
        assert_eq!(writer.add(id, &tile_of(id)).unwrap_err().code(), code);
    }
    // Only the hidden temporary until it is finished; dropped, nothing stays.
    assert!(!dir.path().join("r.pmtiles").exists());
    assert_eq!(files(dir.path()), 1);
    drop(writer);
    assert_eq!(files(dir.path()), 0);
}
