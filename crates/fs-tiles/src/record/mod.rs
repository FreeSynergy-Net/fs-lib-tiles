//! The tile source record, the kinds that open it, and the link a chain asks.
//!
//! Pattern: Value object + Prototype (the record) and Abstract Factory in a Registry (the readers) – a provider is a
//! catalog entry, never code (CLAUDE.md §7a.10/11). The record EXTENDS `fs_delivery::SourceRecord` by holding one and
//! delegating (§7a.3).

mod kind;
mod link;
mod matrix;
mod profile;
mod readers;
mod supplied;
#[cfg(feature = "conformance")]
pub(crate) use supplied::supplied_record;
mod tile_record;

pub use kind::{KindName, TileKind};
pub use link::TileLink;
pub use matrix::{Crs, MatrixSet, TileMatrix};
pub use profile::{ChainProfile, MapChainSubject};
pub use readers::{OpenEnv, ReaderKind, Readers};
pub use tile_record::TileSourceRecord;
