//! The rules of [`RangeRead`], on a source that holds an archive.
//!
//! Pattern: Strategy – each rule is one promise.

use std::num::NonZeroU32;

use async_trait::async_trait;
use fs_delivery::{ByteRange, RangeAnswer};
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};
use futures_util::future::{FutureExt, LocalBoxFuture};

use super::PmtilesKitCode;
use crate::RangeRead;

/// The header of an archive: every archive has at least these bytes.
const HEADER: u32 = 127;

/// What the suite runs on.
pub struct RangeReadFixture<'a> {
    /// The source under test.
    pub source: &'a dyn RangeRead,
}

/// The suite every [`RangeRead`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct RangeReadSuite;

/// Runs [`RangeReadSuite`] on `source`.
pub async fn check_range_read(source: &dyn RangeRead) -> Report {
    let mut fixture = RangeReadFixture { source };
    run(&RangeReadSuite, &mut fixture, &Options::default()).await
}

async fn read(source: &dyn RangeRead, offset: u64, length: u32) -> Option<RangeAnswer> {
    let range = ByteRange::new(offset, NonZeroU32::new(length)?).ok()?;
    source.read(range).await.ok()
}

fn length<'f>(f: &'f RangeReadFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        for asked in [1, HEADER, 16 * 1024] {
            let Some(answer) = read(f.source, 0, asked).await else {
                return false;
            };
            let got = answer.as_bytes().len();
            if got > asked as usize || got < asked.min(HEADER) as usize {
                return false;
            }
        }
        true
    }
    .boxed_local()
}

fn stable<'f>(f: &'f RangeReadFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        let first = read(f.source, 0, HEADER).await;
        first.is_some() && first == read(f.source, 0, HEADER).await
    }
    .boxed_local()
}

fn offset<'f>(f: &'f RangeReadFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        let (Some(whole), Some(part)) =
            (read(f.source, 0, HEADER).await, read(f.source, 7, 10).await)
        else {
            return false;
        };
        whole.as_bytes().get(7..17) == Some(part.as_bytes())
    }
    .boxed_local()
}

fn sourced<'f>(f: &'f RangeReadFixture<'_>) -> LocalBoxFuture<'f, bool> {
    async {
        fs_delivery::kit::check_sourced(f.source)
            .await
            .is_conformant()
    }
    .boxed_local()
}

type Holds = for<'f, 'a> fn(&'f RangeReadFixture<'a>) -> LocalBoxFuture<'f, bool>;

/// One promise.
struct Promise {
    id: &'static str,
    code: PmtilesKitCode,
    holds: Holds,
}

#[async_trait(?Send)]
impl<'a> Rule<RangeReadFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        RuleId::new(self.id)
    }

    async fn check(&self, fixture: &mut RangeReadFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture).await)
    }
}

impl<'a> Suite<RangeReadFixture<'a>> for RangeReadSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("pmtiles.range-read")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<RangeReadFixture<'a>>>> {
        let table: [(&'static str, PmtilesKitCode, Holds); 4] = [
            ("range.as-asked", PmtilesKitCode::Length, length),
            ("range.same-answer", PmtilesKitCode::Unstable, stable),
            ("range.at-its-offset", PmtilesKitCode::Offset, offset),
            ("range.is-sourced", PmtilesKitCode::Sourced, sourced),
        ];
        table
            .into_iter()
            .map(|(id, code, holds)| -> Box<dyn Rule<RangeReadFixture<'a>>> {
                Box::new(Promise { id, code, holds })
            })
            .collect()
    }
}
