//! The download of one region.
//!
//! Pattern: Facade over Command + Observer – refuses at the start what the terms or the limits forbid, then runs.

use std::sync::Arc;

use fs_delivery::Use;
use fs_kernel_decision::Ruling;
use fs_kernel_types::coded::Coded;
use fs_tiles::{ByteSize, TileCode, TileCount, TileSource};
use fs_tiles_pmtiles::{ArchiveAbout, ArchivePath, ArchiveReport, PmtilesWriter};

use crate::estimate::{Estimate, SampleSize, estimate};
use crate::observer::{Carry, Progress, ProgressObserver};
use crate::{RegionLimits, RegionOrder, plan};

/// Pattern: Value object – what a finished download brought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionReport {
    archive: ArchiveReport,
    progress: Progress,
}

impl RegionReport {
    /// Tiles in the package.
    #[must_use]
    pub fn written(&self) -> TileCount {
        self.archive.tiles()
    }

    /// Tiles the source did not have.
    #[must_use]
    pub fn missing(&self) -> TileCount {
        self.progress.missing()
    }

    /// Bytes of the tiles, unpacked.
    #[must_use]
    pub fn payload(&self) -> ByteSize {
        self.progress.bytes()
    }

    /// Size of the package file.
    #[must_use]
    pub fn size(&self) -> ByteSize {
        self.archive.size()
    }
}

/// Pattern: Facade – an area of a [`TileSource`] into a PMTiles package.
pub struct RegionDownload {
    source: Arc<dyn TileSource>,
    order: RegionOrder,
    limits: RegionLimits,
}

impl RegionDownload {
    /// Sets up the download; nothing is asked of the source yet.
    ///
    /// # Errors
    /// `terms-forbid`: the source forbids loading ahead or offline use. `invalid-zoom`: past the zoom limit.
    /// `too-many-tiles`: a larger area than the limit.
    pub fn new(
        source: Arc<dyn TileSource>,
        order: RegionOrder,
        limits: RegionLimits,
    ) -> Result<Self, Coded<TileCode>> {
        let may = |what| matches!(source.terms().allows(what), Ruling::Yes(()));
        if !(may(Use::Prefetch) && may(Use::Offline)) {
            return Err(Coded::new(TileCode::TermsForbid));
        }
        if order.coverage.zooms().max() > limits.tiles().max_zoom() {
            return Err(Coded::new(TileCode::InvalidZoom));
        }
        if order.coverage.count() > limits.most() {
            return Err(Coded::new(TileCode::TooManyTiles));
        }
        Ok(Self {
            source,
            order,
            limits,
        })
    }

    /// The tile count and a guess of the size, measuring at most `sample` tiles; a rate of the Terms
    /// paces every request.
    ///
    /// # Errors
    /// `empty`: the source has none of the ordered levels. Any failure of the source.
    pub async fn estimate(&self, sample: SampleSize) -> Result<Estimate, Coded<TileCode>> {
        let coverage = plan::offered(self.order.coverage, self.source.info())?;
        estimate(self.source.as_ref(), coverage, sample).await
    }

    /// Loads every tile into `target`, which appears only when all is there; a rate of the Terms paces every request.
    ///
    /// # Errors
    /// `cancelled`: the observer said stop. `empty`: the source had no tile. `io`: also when `target` exists. Any
    /// failure of the source. In each case nothing stays.
    pub async fn download(
        &self,
        target: &ArchivePath,
        observer: &mut dyn ProgressObserver,
    ) -> Result<RegionReport, Coded<TileCode>> {
        // A lazy source tells its levels only once it is open.
        self.source.refresh().await?;
        let coverage = plan::offered(self.order.coverage, self.source.info())?;
        let mut about = ArchiveAbout::new(self.order.name.clone(), coverage);
        let credit = self
            .source
            .terms()
            .attribution()
            .or(self.order.attribution.as_ref());
        if let Some(credit) = credit {
            about = about.with_attribution(credit.clone());
        }
        let mut writer = PmtilesWriter::create(target, about, self.limits.tiles())?;
        let mut progress = Progress {
            done: 0,
            total: coverage.count().get(),
            missing: 0,
            bytes: 0,
        };
        for (index, id) in (0_u64..).zip(coverage.tiles()) {
            if index > 0
                && let Some(rate) = self.source.terms().rate()
            {
                tokio::time::sleep(rate.pause()).await;
            }
            match self.source.tile(id).await? {
                Some(tile) => {
                    progress.bytes += tile.size().bytes();
                    writer.add(id, &tile)?;
                }
                None => progress.missing += 1,
            }
            progress.done += 1;
            if observer.progressed(&progress) == Carry::Stop {
                return Err(Coded::new(TileCode::Cancelled));
            }
        }
        Ok(RegionReport {
            archive: writer.finish()?,
            progress,
        })
    }
}
