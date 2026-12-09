//! The conformance kit of [`crate::RangeRead`] and the hostile archives, on the shared frame `fs-conformance`.
//! Feature `conformance`; test equipment, never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise; every implementor runs it, and mutants prove that each rule can
//! fail. What only a transport can do (too long a body, a redirect, TLS lost) is the kit of `HttpReach`.

mod code;
mod hostile;
mod range_read;

pub use code::PmtilesKitCode;
pub use hostile::{HostileFixture, HostileSuite, Serve, hostile};
pub use range_read::{RangeReadFixture, RangeReadSuite, check_range_read};
