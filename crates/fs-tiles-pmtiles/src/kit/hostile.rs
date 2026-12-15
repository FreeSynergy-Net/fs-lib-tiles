//! Archives that lie, read through any [`RangeRead`]: each is refused with its code.
//!
//! Pattern: Strategy – each rule is one hostile archive; [`Serve`] is how the implementor under test holds it.

mod cases;

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};
use futures_util::future::LocalBoxFuture;

use super::PmtilesKitCode;
use crate::RangeRead;
use cases::{CASES, Case};

/// The implementor under test, holding the archive `bytes`.
pub type Serve = Box<dyn Fn(Vec<u8>) -> LocalBoxFuture<'static, Box<dyn RangeRead>>>;

/// What the suite runs on.
pub struct HostileFixture {
    /// How a source over given bytes is made.
    pub serve: Serve,
}

/// The suite of hostile archives.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostileSuite;

/// Runs [`HostileSuite`] on the sources `serve` makes.
pub async fn hostile(serve: Serve) -> Report {
    let mut fixture = HostileFixture { serve };
    run(&HostileSuite, &mut fixture, &Options::default()).await
}

#[async_trait(?Send)]
impl Rule<HostileFixture> for Case {
    fn id(&self) -> RuleId {
        RuleId::new(self.id)
    }

    async fn check(&self, fixture: &mut HostileFixture, _cx: &Cx) -> Verdict {
        PmtilesKitCode::Accepted.unless(self.is_refused(&fixture.serve).await)
    }
}

impl Suite<HostileFixture> for HostileSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("pmtiles.hostile")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<HostileFixture>>> {
        CASES
            .iter()
            .map(|case| -> Box<dyn Rule<HostileFixture>> { Box::new(*case) })
            .collect()
    }
}
