//! The attribution floor for a map viewer: every source it used is credited, and the credit cannot be hidden.
//!
//! Pattern: Strategy – one rule object per promise; EVERY map viewer implementor runs it (the floor of §5 of
//! `CUT-map-sources-catalog.md`). Interfaces only (SC-2): the check is `todo!()` until SC-3.

#![allow(
    clippy::todo,
    clippy::needless_pass_by_value,
    reason = "SC-2 delivers interfaces only: every body is todo!() until SC-3 (CUT-map-sources-catalog.md section 6)"
)]

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::CreditSurface;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::TilesKitCode;
use crate::TileSource;

/// What the suite runs on: the surface of the viewer and the sources the test view used.
pub struct AttributionFixture<'a> {
    /// Where the viewer shows its credits.
    pub surface: &'a dyn CreditSurface,
    /// The sources the test view drew from (at least two with a credit, one of them twice).
    pub used: &'a [Arc<dyn TileSource>],
}

/// The suite every map viewer runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct AttributionSuite;

/// Runs [`AttributionSuite`]. The rule `tile-credits.every-used-source-shown`: after the viewer was told the credits
/// of `used` (`Credits::of`), `surface.shown()` holds the credit of every used source whose terms ask one, each once,
/// and a source that was not used adds none.
pub async fn check_attribution_floor(
    surface: &dyn CreditSurface,
    used: &[Arc<dyn TileSource>],
) -> Report {
    let mut fixture = AttributionFixture { surface, used };
    run(&AttributionSuite, &mut fixture, &Options::default()).await
}

/// The one promise.
struct EveryUsedSourceShown;

#[async_trait(?Send)]
impl<'a> Rule<AttributionFixture<'a>> for EveryUsedSourceShown {
    fn id(&self) -> RuleId {
        RuleId::new("tile-credits.every-used-source-shown")
    }

    async fn check(&self, fixture: &mut AttributionFixture<'a>, _cx: &Cx) -> Verdict {
        let _ = (fixture, TilesKitCode::Credits);
        todo!("SC-3")
    }
}

impl<'a> Suite<AttributionFixture<'a>> for AttributionSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.attribution")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<AttributionFixture<'a>>>> {
        vec![Box::new(EveryUsedSourceShown)]
    }
}
