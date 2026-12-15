//! The tile source record and the chain profile: DATA over the released `TileSource`, `Sourced` and `Terms`.
//!
//! Pattern: Value object + Prototype (the record) and Strategy in a Registry (the chain profile is a profile of the
//! subject `map-chain`) – a provider is a catalog entry, never code (CLAUDE.md §7a.10/11). The record EXTENDS
//! `fs_delivery::SourceRecord` by holding one and delegating (§7a.3).
//!
//! Interfaces only (SC-2 of `CUT-map-sources-catalog.md`): every body is `todo!()` until SC-3.

#![allow(
    clippy::todo,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "SC-2 delivers interfaces only: every body is todo!() until SC-3 (CUT-map-sources-catalog.md section 6)"
)]

mod kind;
mod matrix;
mod opened;
mod profile;
mod tile_record;

pub use kind::{KindName, OpenEnv, ReaderKind, Readers, TileKind};
pub use matrix::{Crs, MatrixSet, TileMatrix};
pub use opened::{ChainBuilt, OpenedSources, Scoped};
pub use profile::{Applicability, ChainLink, ChainProfile, ChainSubject, LinkRole};
pub use tile_record::TileSourceRecord;
