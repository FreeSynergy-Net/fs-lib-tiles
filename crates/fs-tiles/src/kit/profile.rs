//! The rules of a chain profile and of the chain it builds.
//!
//! Pattern: Strategy – each rule is one promise. Interfaces only (SC-2): the checks are `todo!()` until SC-3.

#![allow(
    clippy::todo,
    clippy::needless_pass_by_value,
    reason = "SC-2 delivers interfaces only: every body is todo!() until SC-3 (CUT-map-sources-catalog.md section 6)"
)]

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::TilesKitCode;
use crate::{ChainProfile, OpenedSources, SourceName, TileSourceRecord};

/// What the suite runs on: the profile, the records its links name, and what the host has opened of them.
pub struct ProfileFixture<'a> {
    /// The profile under test.
    pub profile: &'a ChainProfile,
    /// The records by their name in the host's source list.
    pub records: &'a [(SourceName, TileSourceRecord)],
    /// What is open (the enabled ones).
    pub opened: &'a OpenedSources,
}

/// The suite every chain profile runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProfileSuite;

/// Runs [`ProfileSuite`] on `profile`. The rules:
/// - `chain-profile.every-link-reachable`: each link that is not the fallback applies where its record answers, and
///   every tile of the world is answered by some link or by the fallback;
/// - `chain-profile.order-is-data`: the chain asks its links in the order of the profile, and a profile with the links
///   reordered builds a chain reordered the same way (no order in code);
/// - `chain-profile.skips-are-told`: a link whose source is not open is left out and named in `ChainBuilt::skipped`,
///   never dropped silently, and never replaced by a source the profile does not name;
/// - `chain-profile.chain-is-anonymous`: the built chain claims no login (each link asks for its own key).
pub async fn check_chain_profile(
    profile: &ChainProfile,
    records: &[(SourceName, TileSourceRecord)],
    opened: &OpenedSources,
) -> Report {
    let mut fixture = ProfileFixture {
        profile,
        records,
        opened,
    };
    run(&ProfileSuite, &mut fixture, &Options::default()).await
}

/// One promise.
struct Promise {
    id: RuleId,
    code: TilesKitCode,
    holds: fn(&ProfileFixture<'_>) -> bool,
}

#[async_trait(?Send)]
impl<'a> Rule<ProfileFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut ProfileFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture))
    }
}

impl<'a> Suite<ProfileFixture<'a>> for ProfileSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("tiles.profile")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<ProfileFixture<'a>>>> {
        let promise = |id: &'static str, code, holds| -> Box<dyn Rule<ProfileFixture<'a>>> {
            Box::new(Promise {
                id: RuleId::new(id),
                code,
                holds,
            })
        };
        vec![
            promise(
                "chain-profile.every-link-reachable",
                TilesKitCode::Reachable,
                |_| todo!("SC-3"),
            ),
            promise("chain-profile.order-is-data", TilesKitCode::Order, |_| {
                todo!("SC-3")
            }),
            promise(
                "chain-profile.skips-are-told",
                TilesKitCode::Failure,
                |_| todo!("SC-3"),
            ),
            promise(
                "chain-profile.chain-is-anonymous",
                TilesKitCode::Login,
                |_| todo!("SC-3"),
            ),
        ]
    }
}
