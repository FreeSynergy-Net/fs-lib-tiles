//! The conformance kit of [`crate::TileSource`] and of a chain of sources, on the shared frame `fs-conformance`.
//! Feature `conformance`; test equipment, never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise; every implementor runs it, and mutants prove that each rule
//! can fail.

mod attribution;
mod chain;
mod code;
mod profile;
mod record;
mod tile_source;

pub use attribution::{AttributionFixture, AttributionSuite, check_attribution_floor};
pub use chain::{ChainFixture, ChainSuite, MakeChain, check_chain};
pub use code::TilesKitCode;
pub use profile::{ProfileFixture, ProfileSuite, check_chain_profile};
pub use record::{TileRecordFixture, TileRecordSuite, check_tile_record};
pub use tile_source::{Fixture, TileSourceFixture, TileSourceSuite, check_tile_source};
