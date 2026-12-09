//! PMTiles v3 archives of vector tiles behind [`fs_tiles::TileSource`].
//!
//! Pattern: Adapter – the foreign `pmtiles` reader reads through [`RangeRead`] and shows nothing of its own types;
//! between the two stands a guard that bounds what an archive can make us read and unpack.
//!
//! Not here: where the list of archives comes from, keeping tiles on disk.

#![deny(missing_docs)]

mod archive;
mod backend;
mod decode;
mod directories;
mod failure;
mod file;
mod guard;
mod http;
#[cfg(feature = "conformance")]
pub mod kit;
mod range;
mod reopening;
#[cfg(feature = "testutil")]
pub mod testutil;
mod writer;

pub use archive::PmtilesArchive;
pub use file::{ArchivePath, FileRange};
pub use http::HttpRange;
pub use range::RangeRead;
pub use reopening::{OpenTiming, Reopening};
pub use writer::{ArchiveAbout, ArchiveReport, PmtilesWriter, TileCompression};
