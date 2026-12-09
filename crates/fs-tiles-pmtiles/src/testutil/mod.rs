//! Test/example helpers: a loopback range server, crafted archives and a PMTiles fixture.
//!
//! Pattern: Fake (test double) — keeps tests and the example off public servers.

// Test equipment, moved as it is: it panics where a test should fail, and lays out bytes by hand.
#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::cast_possible_truncation,
    clippy::too_many_lines
)]

mod crafted;
mod fixture;
mod server;

pub use crafted::{archive, big_directory, brotli, directory, gzip, leaf_at_zero};
pub use fixture::{payload, write_fixture, write_labelled};
pub use server::RangeServer;
