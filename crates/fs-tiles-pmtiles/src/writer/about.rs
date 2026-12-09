//! What an archive says about itself.
//!
//! Pattern: Value object – written into the PMTiles header and its metadata JSON (a fact of the format).

use fs_delivery::Attribution;
use fs_tiles::{Coverage, RegionName};
use pmtiles::{Compression, PmTilesWriter, TileType};
use serde_json::json;

/// How the tiles of an archive are packed: what we read, so never zstd (a C library).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileCompression {
    /// As they are.
    None,
    /// Gzip.
    #[default]
    Gzip,
    /// Brotli.
    Brotli,
}

/// Pattern: Value object – name, area, credit and packing of an archive.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchiveAbout {
    name: RegionName,
    coverage: Coverage,
    attribution: Option<Attribution>,
    compression: TileCompression,
}

impl ArchiveAbout {
    /// The archive `name` of `coverage`, gzip, without a credit.
    #[must_use]
    pub fn new(name: RegionName, coverage: Coverage) -> Self {
        Self {
            name,
            coverage,
            attribution: None,
            compression: TileCompression::default(),
        }
    }

    /// With the credit the data asks for.
    #[must_use]
    pub fn with_attribution(mut self, attribution: Attribution) -> Self {
        self.attribution = Some(attribution);
        self
    }

    /// With its tiles packed this way.
    #[must_use]
    pub fn with_compression(mut self, compression: TileCompression) -> Self {
        self.compression = compression;
        self
    }

    pub(super) fn coverage(&self) -> Coverage {
        self.coverage
    }

    pub(super) fn header(self) -> PmTilesWriter {
        let bounds = self.coverage.bounds();
        // The header has no box over the antimeridian: all longitudes then.
        let (west, east) = if bounds.parts().len() > 1 {
            (-180.0, 180.0)
        } else {
            (bounds.west().degrees(), bounds.east().degrees())
        };
        let (south, north) = (bounds.south().degrees(), bounds.north().degrees());
        let zooms = self.coverage.zooms();
        let (low, high) = (zooms.min().level(), zooms.max().level());
        let attribution = self.attribution.as_ref().map(ToString::to_string);
        let metadata = json!({
            "name": self.name.as_str(),
            "attribution": attribution,
            "bounds": [west, south, east, north],
            "minzoom": low,
            "maxzoom": high,
            "generator": "fs-tiles-pmtiles",
        });
        let compression = match self.compression {
            TileCompression::None => Compression::None,
            TileCompression::Gzip => Compression::Gzip,
            TileCompression::Brotli => Compression::Brotli,
        };
        PmTilesWriter::new(TileType::Mvt)
            .tile_compression(compression)
            .min_zoom(low)
            .max_zoom(high)
            .bounds(west, south, east, north)
            .center(f64::midpoint(west, east), f64::midpoint(south, north))
            .center_zoom(low + (high - low) / 2)
            .metadata(metadata.to_string())
    }
}
