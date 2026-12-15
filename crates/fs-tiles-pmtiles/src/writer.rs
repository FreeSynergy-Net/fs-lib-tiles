//! Writing an archive.
//!
//! Pattern: Builder – the writer of the `pmtiles` crate behind our own types: tiles in TileID (Hilbert) order into a
//! hidden temporary beside the target, which becomes visible only when the archive is finished.

mod about;
mod temporary;

use std::fs;

use fs_kernel_types::coded::Coded;
use fs_tiles::{ByteSize, Coverage, TileCode, TileCount, TileData, TileId, TileLimits};
use pmtiles::{PmTilesStreamWriter, TileCoord, TileId as ArchiveId};

use temporary::Temporary;

pub use about::{ArchiveAbout, TileCompression};

use crate::ArchivePath;

fn io<E>(_: E) -> Coded<TileCode> {
    Coded::new(TileCode::Io)
}

/// Pattern: Value object – what was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArchiveReport {
    tiles: TileCount,
    size: ByteSize,
}

impl ArchiveReport {
    /// Tiles in the archive.
    #[must_use]
    pub fn tiles(&self) -> TileCount {
        self.tiles
    }

    /// Size of the file.
    #[must_use]
    pub fn size(&self) -> ByteSize {
        self.size
    }
}

/// Pattern: Builder – writes ONE PMTiles v3 archive of MVT tiles. Dropped without [`PmtilesWriter::finish`], nothing
/// of it stays.
pub struct PmtilesWriter {
    // Before `temporary`: the file is closed before it is removed.
    writer: PmTilesStreamWriter<fs::File>,
    temporary: Temporary,
    target: ArchivePath,
    coverage: Coverage,
    limits: TileLimits,
    last: Option<u64>,
    tiles: u64,
}

impl PmtilesWriter {
    /// Starts the archive that is to become `target`.
    ///
    /// # Errors
    /// `io`: no folder, or `target` exists. `invalid-zoom`: the coverage goes past the zoom limit.
    pub fn create(
        target: &ArchivePath,
        about: ArchiveAbout,
        limits: &TileLimits,
    ) -> Result<Self, Coded<TileCode>> {
        let coverage = about.coverage();
        if coverage.zooms().max() > limits.max_zoom() {
            return Err(Coded::new(TileCode::InvalidZoom));
        }
        free(target)?;
        let (temporary, file) = Temporary::beside(target.as_path()).map_err(io)?;
        Ok(Self {
            writer: about.header().create(file).map_err(io)?,
            temporary,
            target: target.clone(),
            coverage,
            limits: *limits,
            last: None,
            tiles: 0,
        })
    }

    /// Adds the tile `id`.
    ///
    /// # Errors
    /// `out-of-order`: not after the last one. `outside-coverage`. `too-large`: above the tile limit. `io`.
    pub fn add(&mut self, id: TileId, data: &TileData) -> Result<(), Coded<TileCode>> {
        if !self.coverage.contains(id) {
            return Err(Coded::new(TileCode::OutsideCoverage));
        }
        if data.size() > self.limits.tile_bytes() {
            return Err(Coded::new(TileCode::TooLarge));
        }
        let coord = TileCoord::new(id.zoom().level(), id.x(), id.y())
            .map_err(|_| Coded::new(TileCode::InvalidTile))?;
        let place = ArchiveId::from(coord).value();
        if self.last.is_some_and(|last| place <= last) {
            return Err(Coded::new(TileCode::OutOfOrder));
        }
        self.writer.add_tile(coord, data.as_bytes()).map_err(io)?;
        self.last = Some(place);
        self.tiles += 1;
        Ok(())
    }

    /// Writes header, directories and metadata, then gives the archive its name.
    ///
    /// # Errors
    /// `empty`: no tile was added. `io`: also when `target` came to exist meanwhile.
    pub fn finish(self) -> Result<ArchiveReport, Coded<TileCode>> {
        if self.tiles == 0 {
            return Err(Coded::new(TileCode::Empty));
        }
        self.writer.finalize().map_err(io)?;
        let size = fs::metadata(self.temporary.path()).map_err(io)?.len();
        free(&self.target)?;
        self.temporary.becomes(self.target.as_path()).map_err(io)?;
        Ok(ArchiveReport {
            tiles: TileCount::new(self.tiles),
            size: ByteSize::new(size),
        })
    }
}

/// Nothing is there under the name of the target, not even a link.
fn free(target: &ArchivePath) -> Result<(), Coded<TileCode>> {
    match fs::symlink_metadata(target.as_path()) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(Coded::new(TileCode::Io)),
    }
}
