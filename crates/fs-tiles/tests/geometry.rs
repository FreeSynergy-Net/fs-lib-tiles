//! Tile ids and coverage: the tests of fs-maps `coord.rs` and `bbox.rs` on the new interface, and the curve order.
//!
//! Pattern: Value object – ids and coverage are checked through their public values only.

use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_types::GeoPoint;
use fs_tiles::{Coverage, TileCode, TileId, TileLimits, Zoom, ZoomRange};

fn zoom(level: u8) -> Zoom {
    Zoom::new(level, &TileLimits::default()).unwrap()
}

fn bounds(west: f64, south: f64, east: f64, north: f64) -> Bounds {
    Bounds::new(
        Longitude::new(west).unwrap(),
        Latitude::new(south).unwrap(),
        Longitude::new(east).unwrap(),
        Latitude::new(north).unwrap(),
    )
    .unwrap()
}

fn coverage(area: Bounds, min: u8, max: u8) -> Coverage {
    Coverage::new(&area, ZoomRange::new(zoom(min), zoom(max)).unwrap())
}

#[test]
fn known_tiles() {
    let at = |z, lon, lat| {
        let tile = TileId::containing(&GeoPoint::from_lat_lon(lat, lon).unwrap(), zoom(z));
        (tile.x(), tile.y())
    };
    // Berlin Brandenburg Gate
    assert_eq!(at(0, 13.4, 52.5), (0, 0));
    assert_eq!(at(10, 13.3777, 52.5163), (550, 335));
    assert_eq!(at(1, -179.0, 80.0), (0, 0));
}

#[test]
fn rejects_bad_tiles_and_zooms() {
    assert_eq!(
        TileId::new(zoom(1), 2, 0).unwrap_err().code(),
        TileCode::InvalidTile
    );
    assert_eq!(
        Zoom::new(23, &TileLimits::default()).unwrap_err().code(),
        TileCode::InvalidZoom
    );
    assert!(ZoomRange::new(zoom(2), zoom(1)).is_err());
}

#[test]
fn counts() {
    let world = bounds(-180.0, -90.0, 180.0, 90.0);
    assert_eq!(coverage(world, 0, 0).count().get(), 1);
    assert_eq!(coverage(world, 3, 3).count().get(), 64);
    let berlin = bounds(13.0, 52.3, 13.8, 52.7);
    let per = coverage(berlin, 10, 12).per_zoom();
    assert!(per[0].1.get() >= 1);
    assert!(per[2].1 > per[0].1);
}

/// The step of a tile on the Hilbert curve of its level, by the algorithm of the `PMTiles` description.
fn step(tile: TileId) -> u64 {
    let (mut x, mut y) = (u64::from(tile.x()), u64::from(tile.y()));
    let (mut d, mut s) = (0, (1_u64 << tile.zoom().level()) / 2);
    while s > 0 {
        let rx = u64::from(x & s > 0);
        let ry = u64::from(y & s > 0);
        d += s * s * ((3 * rx) ^ ry);
        if ry == 0 {
            if rx == 1 {
                x = s.wrapping_mul(2).wrapping_sub(1).wrapping_sub(x);
                y = s.wrapping_mul(2).wrapping_sub(1).wrapping_sub(y);
            }
            std::mem::swap(&mut x, &mut y);
        }
        s /= 2;
    }
    d
}

#[test]
fn tiles_come_once_each_in_curve_order() {
    for area in [
        bounds(-20.0, -30.0, 70.0, 60.0),
        bounds(13.0, 52.3, 13.8, 52.7),
        bounds(170.0, -10.0, -170.0, 10.0),
        bounds(10.0, -10.0, 9.0, 10.0),
    ] {
        let covered = coverage(area, 0, 7);
        let keys: Vec<(u8, u64)> = covered
            .tiles()
            .map(|t| (t.zoom().level(), step(t)))
            .collect();
        assert_eq!(keys.len() as u64, covered.count().get(), "{area}");
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "{area}");
    }
}

#[test]
fn a_box_over_the_antimeridian_is_both_ends() {
    let covered = coverage(bounds(170.0, -10.0, -170.0, 10.0), 5, 5);
    let columns: std::collections::BTreeSet<u32> = covered.tiles().map(|t| t.x()).collect();
    assert_eq!(columns.into_iter().collect::<Vec<_>>(), [0, 31]);
    assert!(covered.overlaps(&bounds(175.0, 0.0, 176.0, 1.0)));
    assert!(!covered.overlaps(&bounds(0.0, 0.0, 1.0, 1.0)));
}
