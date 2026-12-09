//! What a rule of the kit reports (ADR 0057).
//!
//! Pattern: Value object – the catalog of the kit behind `ErrorCode`.

use fs_conformance::{Coded, ErrorCode, Verdict};

/// The promise that was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CacheKitCode {
    /// The cached source answered otherwise than the source.
    Answers,
    /// The cached source tells something else about itself.
    Source,
    /// A source that forbids caching was written to the store.
    Forbidden,
    /// A copy answered for a source that is away although offline use is forbidden.
    Offline,
}

impl ErrorCode for CacheKitCode {
    const PREFIX: &'static str = "tiles-cache-kit-error-";

    const ALL: &'static [Self] = &[
        Self::Answers,
        Self::Source,
        Self::Forbidden,
        Self::Offline,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Answers => "answers",
            Self::Source => "source",
            Self::Forbidden => "forbidden",
            Self::Offline => "offline",
        }
    }
}

impl CacheKitCode {
    /// Pass when the promise holds, else this code.
    pub(super) fn unless(self, holds: bool) -> Verdict {
        if holds {
            Verdict::Pass
        } else {
            Verdict::Fail(Coded::new(self).erase())
        }
    }
}
