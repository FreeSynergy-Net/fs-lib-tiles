//! The rules of a tile link: the record is the one truth, and a host-supplied link claims nothing.
//!
//! Pattern: Strategy – each rule is one promise of a link; every way of making a link runs them. A hostile link per rule
//! proves each row can fail (`tests_link.rs`).

use async_trait::async_trait;
use fs_delivery::{Origin, Recorded, Sourced};
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::TilesKitCode;
use crate::TileLink;

/// How the link under test was made: the rows ask what each way of making promises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkMade {
    /// By `TileLink::host_supplied`: no catalog entry.
    HostSupplied,
    /// By `TileLink::new` from a catalog record.
    Catalogued,
}

/// What the suite runs on.
pub struct LinkFixture<'a> {
    /// The link under test.
    pub link: &'a TileLink,
    /// How it was made.
    pub made: LinkMade,
}

/// The suite every tile link runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkSuite;

/// Runs [`LinkSuite`] on `link`. The rules:
/// - `tile-link.record-is-the-truth`: the terms and the reach the link reports are the record's;
/// - `tile-link.host-supplied-claims-nothing`: a link made by `host_supplied` has a record of origin `HostSupplied`, no
///   licence, no check and no page, and a link made from a catalog record is not one.
pub async fn check_tile_link(link: &TileLink, made: LinkMade) -> Report {
    let mut fixture = LinkFixture { link, made };
    run(&LinkSuite, &mut fixture, &Options::default()).await
}

struct Promise {
    id: RuleId,
    holds: fn(&LinkFixture<'_>) -> bool,
}

#[async_trait(?Send)]
impl<'a> Rule<LinkFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut LinkFixture<'a>, _cx: &Cx) -> Verdict {
        TilesKitCode::Link.unless((self.holds)(fixture))
    }
}

fn record_is_the_truth(f: &LinkFixture<'_>) -> bool {
    f.link.terms() == f.link.record().terms() && f.link.reach() == f.link.record().reach()
}

fn host_supplied_claims_nothing(f: &LinkFixture<'_>) -> bool {
    let record = f.link.record();
    let supplied = record.origin() == Origin::HostSupplied;
    match f.made {
        LinkMade::HostSupplied => {
            supplied
                && record.licence().name().is_none()
                && record.checked().is_none()
                && record.pages().pages().next().is_none()
        }
        LinkMade::Catalogued => !supplied,
    }
}

impl<'a> Suite<LinkFixture<'a>> for LinkSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.link")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<LinkFixture<'a>>>> {
        let promise = |id: &'static str, holds| -> Box<dyn Rule<LinkFixture<'a>>> {
            Box::new(Promise {
                id: RuleId::new(id),
                holds,
            })
        };
        vec![
            promise("tile-link.record-is-the-truth", record_is_the_truth),
            promise(
                "tile-link.host-supplied-claims-nothing",
                host_supplied_claims_nothing,
            ),
        ]
    }
}
