//! Web-Mercator: longitude and latitude to the tile's own coordinates.
//!
//! Pattern: Value Object - a pure function over coordinates (no state): the Web-Mercator projection of a point into a tile.

use geo::Coord;

/// The latitude Web-Mercator stops at.
const MAX_LATITUDE: f64 = 85.051_128_779_806_59;

/// Position inside tile `(x, y)` at `zoom`, in `0.0..=extent` for what lies in the tile (outside: beyond).
pub(crate) fn to_tile(lonlat: Coord<f64>, zoom: u8, x: u32, y: u32, extent: f64) -> Coord<f64> {
    let side = f64::from(1_u32 << zoom);
    let lat = lonlat.y.clamp(-MAX_LATITUDE, MAX_LATITUDE).to_radians();
    let world_x = (lonlat.x + 180.0) / 360.0;
    let world_y = 0.5 - (lat.tan() + 1.0 / lat.cos()).ln() / (2.0 * std::f64::consts::PI);
    Coord {
        x: (world_x * side - f64::from(x)) * extent,
        y: (world_y * side - f64::from(y)) * extent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_centre_of_the_world_is_the_centre_of_tile_zero() {
        let c = to_tile(Coord { x: 0.0, y: 0.0 }, 0, 0, 0, 4096.0);
        assert!((c.x - 2048.0).abs() < 1e-6 && (c.y - 2048.0).abs() < 1e-6);
    }

    #[test]
    fn north_is_up() {
        let north = to_tile(Coord { x: 0.0, y: 60.0 }, 0, 0, 0, 4096.0);
        assert!(north.y < 2048.0);
    }
}
