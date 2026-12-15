//! How large a region may be.
//!
//! Pattern: Value object – read from the active profile, never above the ceiling.

mod defaults;

use fs_kernel_types::coded::Coded;
use fs_tiles::{TileCode, TileCount, TileLimits};

/// No profile allows more tiles in one region (floor of this crate).
const CEILING: u64 = 5_000_000;

/// Pattern: Value object – the most tiles of a region, and the tile limits its package is written under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionLimits {
    most: TileCount,
    tiles: TileLimits,
}

impl RegionLimits {
    /// At most `most` tiles, written under `tiles`.
    ///
    /// # Errors
    /// `policy`: none, or more than the ceiling.
    pub fn within_ceilings(most: TileCount, tiles: &TileLimits) -> Result<Self, Coded<TileCode>> {
        if !(1..=CEILING).contains(&most.get()) {
            return Err(Coded::new(TileCode::Policy).with_text("limit", "region-tiles"));
        }
        Ok(Self {
            most,
            tiles: *tiles,
        })
    }

    /// The shipped default (`catalog/settings.toml`) under `tiles`.
    ///
    /// # Panics
    /// Never in a built crate: the shipped file is part of it and a test reads it.
    #[must_use]
    pub fn shipped(tiles: &TileLimits) -> Self {
        defaults::shipped()
            .and_then(|most| Self::within_ceilings(most, tiles).ok())
            .expect("the shipped catalog/settings.toml holds the region limit")
    }

    /// The most tiles of a region.
    #[must_use]
    pub fn most(&self) -> TileCount {
        self.most
    }

    /// The tile limits.
    #[must_use]
    pub fn tiles(&self) -> &TileLimits {
        &self.tiles
    }
}

#[cfg(test)]
mod tests {
    //! Pattern: Specification – each test is one promise of the limits.

    use super::*;

    #[test]
    fn the_shipped_data_is_a_catalog_and_the_ceiling_holds() {
        let text = include_str!("../catalog/settings.toml");
        fs_settings::CatalogFile::parse(text, "fs-tiles-region").unwrap();
        let tiles = TileLimits::default();
        assert_eq!(
            RegionLimits::shipped(&tiles).most(),
            TileCount::new(200_000)
        );
        let with = |n| RegionLimits::within_ceilings(TileCount::new(n), &tiles);
        assert!(with(CEILING).is_ok());
        assert!(with(CEILING + 1).is_err());
        assert!(with(0).is_err());
    }
}
