//! The attribution floor for a map viewer: every source it used is credited, and the credit cannot be hidden.
//!
//! Pattern: Strategy – one rule object per promise; EVERY map viewer implementor runs it (the floor of §5 of
//! `CUT-map-sources-catalog.md`). It extends the row of `fs_delivery::kit::check_credit_surface` with the tile part: the
//! credits come from the sources a view used, each credit once, and nothing is shown that no source asked.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{CreditSurface, Credits, Sourced};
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
/// and nothing a used source did not ask.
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
        let sources: Vec<&dyn Sourced> = fixture
            .used
            .iter()
            .map(|s| s.as_ref() as &dyn Sourced)
            .collect();
        let asked = Credits::of(&sources);
        fixture.surface.show(&asked);
        let shown = fixture.surface.shown();
        let each_once = asked
            .lines()
            .all(|line| shown.lines().filter(|l| *l == line).count() == 1);
        let nothing_else = shown.lines().count() == asked.lines().count();
        TilesKitCode::Credits.unless(each_once && nothing_else)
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
