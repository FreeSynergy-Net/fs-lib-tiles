//! The cutter on small shapes: what is in a tile, what is not, and that a hole stays a hole.

use fs_tiles::{TileId, TileLimits, Zoom};
use fs_tiles_cut::{CutLimits, Cutter, LayerName, SourceFeature, SourceLayer};
use geo::{Geometry, LineString, Polygon};
use mvt_reader::Reader;

fn ring(points: &[(f64, f64)]) -> LineString<f64> {
    LineString::from(points.to_vec())
}

fn cutter(geometry: Geometry<f64>) -> Cutter {
    let layer = SourceLayer::new(
        LayerName::new("land").unwrap(),
        vec![SourceFeature::new(geometry, Some("island".into()))],
    );
    Cutter::new(vec![layer], CutLimits::standard())
}

fn id(zoom: u8, x: u32, y: u32) -> TileId {
    let limits = TileLimits::default();
    TileId::new(Zoom::new(zoom, &limits).unwrap(), x, y).unwrap()
}

#[test]
fn a_square_with_a_hole_is_one_polygon_with_two_rings_in_tile_zero() {
    let outer = ring(&[
        (-20.0, -20.0),
        (20.0, -20.0),
        (20.0, 20.0),
        (-20.0, 20.0),
        (-20.0, -20.0),
    ]);
    let hole = ring(&[
        (-5.0, -5.0),
        (-5.0, 5.0),
        (5.0, 5.0),
        (5.0, -5.0),
        (-5.0, -5.0),
    ]);
    let c = cutter(Geometry::Polygon(Polygon::new(outer, vec![hole])));
    let data = c
        .tile(id(0, 0, 0), &TileLimits::default())
        .unwrap()
        .expect("a tile");
    let reader = Reader::new(data.as_bytes().to_vec()).unwrap();
    let names = reader.get_layer_names().unwrap();
    assert_eq!(names, vec!["land".to_owned()]);
    let features = reader.get_features(0).unwrap();
    assert_eq!(features.len(), 1);
    match &features[0].geometry {
        Geometry::Polygon(p) => assert_eq!(p.interiors().len(), 1),
        Geometry::MultiPolygon(m) => assert_eq!(m.0.len(), 1),
        other => panic!("not a polygon: {other:?}"),
    }
}

#[test]
fn a_tile_that_no_feature_reaches_is_none() {
    let line = Geometry::LineString(ring(&[(10.0, 10.0), (20.0, 20.0)]));
    let c = cutter(line);
    // The line lies north-east; tile (1, 1) at zoom 1 is the south-east quarter.
    assert!(
        c.tile(id(1, 1, 1), &TileLimits::default())
            .unwrap()
            .is_none()
    );
    assert!(
        c.tile(id(1, 1, 0), &TileLimits::default())
            .unwrap()
            .is_some()
    );
}
