//! A tile of the Web-Mercator pyramid (XYZ scheme, y down, as in OSM and PMTiles).
//!
//! Pattern: Value object – a `z/x/y` that cannot be out of range once made.

use std::f64::consts::PI;

use fs_kernel_types::GeoPoint;
use fs_kernel_types::coded::Coded;

use crate::{TileCode, Zoom};

/// The latitude where the Web-Mercator square ends (a fact of the projection).
const MAX_LATITUDE: f64 = 85.051_128_779_806_59;

/// Column and row of the tile containing a position, both inside the pyramid.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // floored and clamped to 0..2^31
pub(crate) fn cell(longitude: f64, latitude: f64, zoom: Zoom) -> (u32, u32) {
    let side = f64::from(zoom.0).exp2();
    let latitude = latitude.clamp(-MAX_LATITUDE, MAX_LATITUDE).to_radians();
    let x = ((longitude + 180.0) / 360.0 * side).floor();
    let y = ((1.0 - (latitude.tan() + 1.0 / latitude.cos()).ln() / PI) / 2.0 * side).floor();
    let last = side - 1.0;
    (x.clamp(0.0, last) as u32, y.clamp(0.0, last) as u32)
}

/// Pattern: Value object – one tile z/x/y; x and y are indices below 2^z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileId {
    pub(crate) zoom: Zoom,
    pub(crate) x: u32,
    pub(crate) y: u32,
}

impl TileId {
    /// The tile in column `x` (west to east) and row `y` (north to south).
    ///
    /// # Errors
    /// `invalid-tile`: outside the pyramid.
    pub fn new(zoom: Zoom, x: u32, y: u32) -> Result<Self, Coded<TileCode>> {
        let side = 1_u64 << zoom.0;
        if u64::from(x) >= side || u64::from(y) >= side {
            return Err(Coded::new(TileCode::InvalidTile));
        }
        Ok(Self { zoom, x, y })
    }

    /// The tile containing `point`; the latitude is clamped to the Web-Mercator range.
    #[must_use]
    pub fn containing(point: &GeoPoint, zoom: Zoom) -> Self {
        let (x, y) = cell(point.lon(), point.lat(), zoom);
        Self { zoom, x, y }
    }

    /// The zoom level.
    #[must_use]
    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// The column.
    #[must_use]
    pub fn x(&self) -> u32 {
        self.x
    }

    /// The row.
    #[must_use]
    pub fn y(&self) -> u32 {
        self.y
    }
}
