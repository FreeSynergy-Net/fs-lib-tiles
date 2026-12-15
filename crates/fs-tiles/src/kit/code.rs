//! What a rule of the kit reports (ADR 0057).
//!
//! Pattern: Value object – the catalog of the kit behind `ErrorCode`.

use fs_kernel_types_conformance::{Coded, ErrorCode, Verdict};

/// The promise that was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TilesKitCode {
    /// A tile of the fixture came back otherwise.
    Present,
    /// A tile the source does not have was not "none".
    Absent,
    /// An answer larger than the limit.
    TooLarge,
    /// A zoom range upside down or above the limit.
    Info,
    /// `tile.read` is neither supported nor refused with a reason.
    Capability,
    /// Calls at the same time gave other answers.
    Concurrent,
    /// The promises of every source are broken.
    Sourced,
    /// The first link did not win, or a later one was asked.
    FirstWins,
    /// A refused id did not stop the chain.
    Refused,
    /// A failure hid a tile, or was lost.
    Failure,
    /// A chain claimed a login of its own, or lost the tile of a link that has one.
    Login,
}

impl ErrorCode for TilesKitCode {
    const PREFIX: &'static str = "tiles-kit-error-";

    const ALL: &'static [Self] = &[
        Self::Present,
        Self::Absent,
        Self::TooLarge,
        Self::Info,
        Self::Capability,
        Self::Concurrent,
        Self::Sourced,
        Self::FirstWins,
        Self::Refused,
        Self::Failure,
        Self::Login,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Absent => "absent",
            Self::TooLarge => "too-large",
            Self::Info => "info",
            Self::Capability => "capability",
            Self::Concurrent => "concurrent",
            Self::Sourced => "sourced",
            Self::FirstWins => "first-wins",
            Self::Refused => "refused",
            Self::Failure => "failure",
            Self::Login => "login",
        }
    }
}

impl TilesKitCode {
    /// Pass when the promise holds, else this code.
    pub(super) fn unless(self, holds: bool) -> Verdict {
        if holds {
            Verdict::Pass
        } else {
            Verdict::Fail(Coded::new(self).erase())
        }
    }
}
