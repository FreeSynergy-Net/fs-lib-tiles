//! The world base path in miniature: features are cut, written to a PMTiles archive in the writer's order, read back
//! through the tile source, and the tile that comes back is the tile that was cut.

use fs_delivery::Terms;
use fs_geo::{Bounds, Latitude, Longitude};
use fs_tiles::{Coverage, RegionName, TileLimits, TileSource, Zoom, ZoomRange};
use fs_tiles_cut::{CutLimits, Cutter, LayerName, SourceFeature, SourceLayer};
use fs_tiles_pmtiles::{ArchiveAbout, ArchivePath, FileRange, PmtilesArchive, PmtilesWriter};
use geo::{Geometry, LineString, Polygon};

fn zoom(level: u8) -> Zoom {
    Zoom::new(level, &TileLimits::default()).unwrap()
}

fn ring(points: &[(f64, f64)]) -> LineString<f64> {
    LineString::from(points.to_vec())
}

#[tokio::test]
async fn cut_tiles_written_and_read_back_are_the_tiles_that_were_cut() {
    let land = Polygon::new(
        ring(&[
            (-60.0, -30.0),
            (60.0, -30.0),
            (60.0, 40.0),
            (-60.0, 40.0),
            (-60.0, -30.0),
        ]),
        vec![],
    );
    let layer = SourceLayer::new(
        LayerName::new("land").unwrap(),
        vec![SourceFeature::new(Geometry::Polygon(land), None)],
    );
    let cutter = Cutter::new(vec![layer], CutLimits::standard());
    let bounds = Bounds::new(
        Longitude::new(-180.0).unwrap(),
        Latitude::new(-85.0).unwrap(),
        Longitude::new(180.0).unwrap(),
        Latitude::new(85.0).unwrap(),
    )
    .unwrap();
    let area = Coverage::new(&bounds, ZoomRange::new(zoom(0), zoom(2)).unwrap());
    let limits = TileLimits::default();

    let dir = tempfile::tempdir().unwrap();
    let target = ArchivePath::new(dir.path().join("world.pmtiles")).unwrap();
    let about = ArchiveAbout::new(RegionName::new("world").unwrap(), area);
    let mut writer = PmtilesWriter::create(&target, about, &limits).unwrap();
    let mut cut = Vec::new();
    for id in area.tiles() {
        if let Some(data) = cutter.tile(id, &limits).unwrap() {
            writer.add(id, &data).unwrap();
            cut.push((id, data));
        }
    }
    let report = writer.finish().unwrap();
    assert!(cut.len() > 3, "land reaches several tiles");
    assert_eq!(report.tiles().get(), cut.len() as u64);

    let read = FileRange::open(&target, Terms::default()).await.unwrap();
    let archive = PmtilesArchive::open(read, &limits).await.unwrap();
    for (id, data) in &cut {
        assert_eq!(
            archive.tile(*id).await.unwrap().as_ref(),
            Some(data),
            "{id:?}"
        );
    }
}
