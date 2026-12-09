//! The conformance kit of the caching Decorator, on the shared frame `fs-conformance`. Feature `conformance`; test
//! equipment, never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise; every user of the Decorator runs it.

mod code;
mod decorator;

pub use code::CacheKitCode;
pub use decorator::{DecoratorFixture, DecoratorSuite, Outage, check_decorator};
