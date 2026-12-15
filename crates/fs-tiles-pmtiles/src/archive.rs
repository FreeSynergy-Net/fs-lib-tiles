//! One opened archive: what it must be, and its tiles within the limits.
//!
//! Pattern: Adapter + Facade – translates the foreign header and reader into [`TileSource`], on top of the guard. A
//! tile source promises uncompressed MVT, so an archive of anything else is refused at open and not later per tile.
//! What one tile costs is bounded by the guard; how many at a time, whatever the source, by the semaphore here.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{DataVersion, Reach, SourceId, Sourced, Terms};
use fs_geo::{Bounds, Latitude, Longitude};
use fs_kernel_types::coded::Coded;
use fs_tiles::{SourceInfo, TileCode, TileData, TileId, TileLimits, TileSource, Zoom, ZoomRange};
use pmtiles::{AsyncPmTilesReader, Compression, Header, TileCoord, TileType};
use tokio::sync::Semaphore;

use crate::RangeRead;
use crate::backend::RangeBackend;
use crate::decode::bounded;
use crate::directories::BoundedDirectories;
use crate::failure::coded;
use crate::guard::{Facts, Guarded, memory};

fn check(header: &Header) -> Result<(), Coded<TileCode>> {
    if header.tile_type != TileType::Mvt {
        return Err(Coded::new(TileCode::ArchiveKind));
    }
    match header.tile_compression {
        Compression::None | Compression::Gzip | Compression::Brotli => Ok(()),
        // zstd needs a C library, FreeSynergy stays pure Rust.
        Compression::Zstd | Compression::Unknown => Err(Coded::new(TileCode::ArchiveCompression)),
    }
}

/// What the header says about its data, as far as it is within the limits and on the globe.
fn info_of(header: &Header, limits: &TileLimits) -> Option<SourceInfo> {
    let min = Zoom::new(header.min_zoom, limits).ok()?;
    let max = Zoom::new(header.max_zoom, limits).unwrap_or(limits.max_zoom());
    let zooms = ZoomRange::new(min, max).ok()?;
    let longitude = |d| Longitude::new(d).ok();
    let latitude = |d| Latitude::new(d).ok();
    let bounds = || {
        Bounds::new(
            longitude(header.min_longitude)?,
            latitude(header.min_latitude)?,
            longitude(header.max_longitude)?,
            latitude(header.max_latitude)?,
        )
        .ok()
    };
    Some(SourceInfo::new(zooms, bounds()))
}

/// Pattern: Adapter + Facade – an opened PMTiles v3 archive of MVT tiles; anything else is refused at open.
pub struct PmtilesArchive<R: RangeRead> {
    read: Arc<R>,
    reader: AsyncPmTilesReader<Guarded<RangeBackend<R>>, BoundedDirectories>,
    facts: Arc<Facts>,
    in_flight: Semaphore,
    limits: TileLimits,
}

impl<R: RangeRead> PmtilesArchive<R> {
    /// Reads header and root directory and checks them.
    ///
    /// # Errors
    /// `archive-kind`, `archive-compression`, `too-large`, or the failure of the source.
    pub async fn open(read: R, limits: &TileLimits) -> Result<Self, Coded<TileCode>> {
        let read = Arc::new(read);
        let facts = Arc::new(Facts::default());
        let guarded = Guarded {
            inner: RangeBackend(read.clone()),
            facts: facts.clone(),
            limits: *limits,
        };
        let directories = BoundedDirectories::new(memory(limits.directory_budget()));
        let reader = AsyncPmTilesReader::try_from_source_and_cache(guarded, directories)
            .await
            .map_err(|e| coded(&e))?;
        check(reader.get_header())?;
        Ok(Self {
            read,
            reader,
            facts,
            in_flight: Semaphore::new(limits.in_flight().get()),
            limits: *limits,
        })
    }
}

impl<R: RangeRead> Sourced for PmtilesArchive<R> {
    fn id(&self) -> &SourceId {
        self.read.id()
    }
    fn terms(&self) -> &Terms {
        self.read.terms()
    }
    fn reach(&self) -> Reach {
        self.read.reach()
    }
}

#[async_trait]
impl<R: RangeRead> TileSource for PmtilesArchive<R> {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        let invalid = || Coded::new(TileCode::InvalidTile);
        if id.zoom() > self.limits.max_zoom() {
            return Err(invalid());
        }
        let coord = TileCoord::new(id.zoom().level(), id.x(), id.y()).map_err(|_| invalid())?;
        let _permit = self
            .in_flight
            .acquire()
            .await
            .map_err(|_| Coded::new(TileCode::Cancelled))?;
        let raw = self.reader.get_tile(coord).await.map_err(|e| coded(&e))?;
        let Some(raw) = raw else { return Ok(None) };
        let compression = self.reader.get_header().tile_compression;
        let limit = memory(self.limits.tile_bytes());
        match bounded(compression, raw, limit).await {
            Ok(Some(tile)) => TileData::within(Vec::from(tile), &self.limits).map(Some),
            Ok(None) => Err(Coded::new(TileCode::TooLarge)),
            Err(_) => Err(Coded::new(TileCode::Io)),
        }
    }

    fn info(&self) -> Option<SourceInfo> {
        info_of(self.reader.get_header(), &self.limits)
    }

    fn version(&self) -> Option<DataVersion> {
        DataVersion::parse(self.facts.version()?).ok()
    }
}
