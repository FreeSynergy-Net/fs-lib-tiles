//! The conformance kit of [`crate::TileSource`] and of a chain of sources, on the shared frame `fs-conformance`.
//! Feature `conformance`; test equipment, never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise; every implementor runs it, and mutants prove that each rule
//! can fail.

mod attribution;
mod chain;
mod code;
mod delivery;
mod link;
mod record;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_credits;
#[cfg(test)]
mod tests_link;
mod tile_source;

pub use attribution::{AttributionFixture, AttributionSuite, check_attribution_floor};
pub use chain::{ChainFixture, ChainSuite, MakeChain, check_chain};
pub use code::TilesKitCode;
pub use delivery::{TileChainSubject, check_tile_dimensions, check_tile_link_chain};
pub use link::{LinkFixture, LinkMade, LinkSuite, check_tile_link};
pub use record::{TileRecordFixture, TileRecordSuite, check_tile_record};
pub use tile_source::{Fixture, TileSourceFixture, TileSourceSuite, check_tile_source};
