//! How large a package will be, before it is loaded.
//!
//! Pattern: Strategy consumer – counts the tiles exactly and measures a few, spread evenly over the area.

use fs_kernel_types::coded::Coded;
use fs_tiles::{ByteSize, Coverage, TileCode, TileCount, TileSource, Zoom};

/// Pattern: Value object – how many tiles to measure; none only counts, without a request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SampleSize(u32);

impl SampleSize {
    /// Up to `tiles` tiles.
    #[must_use]
    pub const fn new(tiles: u32) -> Self {
        Self(tiles)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Pattern: Value object – the count and the guess.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    per_zoom: Vec<(Zoom, TileCount)>,
    tiles: TileCount,
    sampled: SampleSize,
    average: ByteSize,
}

impl Estimate {
    /// Tiles in all.
    #[must_use]
    pub fn tiles(&self) -> TileCount {
        self.tiles
    }

    /// Tiles per level.
    #[must_use]
    pub fn per_zoom(&self) -> &[(Zoom, TileCount)] {
        &self.per_zoom
    }

    /// Tiles that were measured.
    #[must_use]
    pub fn sampled(&self) -> SampleSize {
        self.sampled
    }

    /// Average size of a measured tile; a missing one counts as nothing.
    #[must_use]
    pub fn average(&self) -> ByteSize {
        self.average
    }

    /// Guess for all tiles, unpacked; the package is usually smaller.
    #[must_use]
    pub fn size(&self) -> ByteSize {
        ByteSize::new(self.average.bytes().saturating_mul(self.tiles.get()))
    }
}

pub(crate) async fn estimate(
    source: &dyn TileSource,
    coverage: Coverage,
    sample: SampleSize,
) -> Result<Estimate, Coded<TileCode>> {
    let tiles = coverage.count();
    let picks = u64::from(sample.get()).min(tiles.get());
    let (mut taken, mut bytes) = (0_u64, 0_u64);
    for (index, id) in (0_u64..).zip(coverage.tiles()) {
        if taken == picks {
            break;
        }
        if index == taken * tiles.get() / picks {
            taken += 1;
            if index > 0
                && let Some(rate) = source.terms().rate()
            {
                tokio::time::sleep(rate.pause()).await;
            }
            if let Some(tile) = source.tile(id).await? {
                bytes += tile.size().bytes();
            }
        }
    }
    Ok(Estimate {
        per_zoom: coverage.per_zoom(),
        tiles,
        sampled: SampleSize::new(u32::try_from(picks).unwrap_or(u32::MAX)),
        average: ByteSize::new(bytes.checked_div(picks).unwrap_or(0)),
    })
}
