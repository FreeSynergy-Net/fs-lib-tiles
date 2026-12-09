//! PMTiles fixture generator.
//!
//! Pattern: Builder (test data) – a small archive written with the writer of the `pmtiles` crate.

use std::fs::File;
use std::io;
use std::path::Path;

use pmtiles::{PmTilesWriter, TileCoord, TileId, TileType};

/// The payload of the tile `z/x/y` in a fixture labelled `label`.
#[must_use]
pub fn payload(label: &str, z: u8, x: u32, y: u32) -> Vec<u8> {
    format!("{label} {z}/{x}/{y} {}", "~".repeat(200)).into_bytes()
}

/// Writes a small PMTiles fixture: zoom 0 to `max_zoom`, every tile present.
///
/// # Errors
/// The file cannot be written.
pub fn write_fixture(path: &Path, max_zoom: u8) -> io::Result<()> {
    write_labelled(path, max_zoom, "MVT-FIXTURE")
}

/// [`write_fixture`], each payload beginning with `label`: tells two versions of an archive apart.
///
/// # Errors
/// The file cannot be written.
pub fn write_labelled(path: &Path, max_zoom: u8, label: &str) -> io::Result<()> {
    let mut coords = Vec::new();
    for z in 0..=max_zoom {
        for x in 0..(1_u32 << z) {
            for y in 0..(1_u32 << z) {
                coords.push(TileCoord::new(z, x, y).map_err(io::Error::other)?);
            }
        }
    }
    // In the order of the tile ids, as a clustered archive is.
    coords.sort_by_key(|c| TileId::from(*c).value());
    let mut writer = PmTilesWriter::new(TileType::Mvt)
        .max_zoom(max_zoom)
        .create(File::create(path)?)
        .map_err(io::Error::other)?;
    for c in coords {
        writer
            .add_tile(c, &payload(label, c.z(), c.x(), c.y()))
            .map_err(io::Error::other)?;
    }
    writer.finalize().map_err(io::Error::other)
}
