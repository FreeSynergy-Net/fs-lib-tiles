//! How large a cache is and how long a tile stays fresh.
//!
//! Pattern: Value object – read from the active profile; the source's terms may ask for a longer keep time.

mod defaults;

use std::sync::LazyLock;
use std::time::Duration;

use fs_delivery::Terms;
use fs_tiles::ByteSize;

/// Pattern: Value object – the limits of a cache. The default is the shipped data (`catalog/settings.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheLimits {
    size: ByteSize,
    keep: Option<Duration>,
}

impl CacheLimits {
    /// At most `size` on disk (entry headers included); a tile older than `keep` is asked again. `None`: a tile
    /// stays fresh until it is pushed out.
    #[must_use]
    pub fn new(size: ByteSize, keep: Option<Duration>) -> Self {
        Self { size, keep }
    }

    /// The most a cache may hold.
    #[must_use]
    pub fn size(&self) -> ByteSize {
        self.size
    }

    /// How long a tile stays fresh.
    #[must_use]
    pub fn keep(&self) -> Option<Duration> {
        self.keep
    }

    /// How long a tile of a source with `terms` stays fresh: never shorter than the source asks.
    pub(crate) fn keep_for(&self, terms: &Terms) -> Option<Duration> {
        self.keep
            .map(|keep| keep.max(terms.min_keep().unwrap_or_default()))
    }

    pub(crate) fn resized(self, size: ByteSize) -> Self {
        Self { size, ..self }
    }
}

impl Default for CacheLimits {
    /// # Panics
    /// Never in a built crate: the shipped file is part of it and a test reads it.
    fn default() -> Self {
        static SHIPPED: LazyLock<CacheLimits> = LazyLock::new(|| {
            defaults::shipped().expect("the shipped catalog/settings.toml holds the cache limits")
        });
        *SHIPPED
    }
}

#[cfg(test)]
mod tests {
    //! Pattern: Specification – each test is one promise of the limits.

    use super::*;

    #[test]
    fn the_shipped_data_is_a_catalog_and_gives_one_gibibyte_and_seven_days() {
        let text = include_str!("../catalog/settings.toml");
        fs_settings::CatalogFile::parse(text, "fs-tiles-cache").unwrap();
        let limits = CacheLimits::default();
        assert_eq!(limits.size(), ByteSize::new(1 << 30));
        assert_eq!(limits.keep(), Some(Duration::from_hours(168)));
    }

    #[test]
    fn a_source_can_ask_for_a_longer_keep_time_never_a_shorter_one() {
        let hour = Duration::from_hours(1);
        let day = Duration::from_hours(24);
        let limits = CacheLimits::new(ByteSize::new(1), Some(hour));
        assert_eq!(limits.keep_for(&Terms::default()), Some(hour));
        assert_eq!(
            limits.keep_for(&Terms::default().with_min_keep(day)),
            Some(day)
        );
        let long = CacheLimits::new(ByteSize::new(1), Some(day));
        assert_eq!(
            long.keep_for(&Terms::default().with_min_keep(hour)),
            Some(day)
        );
        let forever = CacheLimits::new(ByteSize::new(1), None);
        assert_eq!(forever.keep_for(&Terms::default().with_min_keep(day)), None);
    }
}
