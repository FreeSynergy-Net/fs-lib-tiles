//! A disk cache around any tile source, with a size limit and a keep time.
//!
//! Pattern: Decorator – [`Cached`] wraps any [`fs_tiles::TileSource`] and keeps what it reads in a [`TileStore`].
//! The cache shows where a person looked, so all of it is for this user alone. A source whose terms forbid caching
//! is passed through: nothing of it is read from or written to disk.
//!
//! Not here: which sources are asked, what is loaded ahead of time.

#![deny(missing_docs)]

mod cached;
#[cfg(feature = "conformance")]
pub mod kit;
mod limits;
mod place;
mod stats;
mod store;

pub use cached::Cached;
pub use limits::CacheLimits;
pub use place::CachePlace;
pub use stats::CacheStats;
pub use store::TileStore;
