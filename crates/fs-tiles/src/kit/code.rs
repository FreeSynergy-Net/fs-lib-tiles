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
    /// A rule of the generic source record failed on a tile record.
    Generic,
    /// A record names a kind no reader is loaded for.
    Kind,
    /// A tile matrix the reader cannot read, or a WMTS without its matrix set.
    Matrix,
    /// An area or a zoom range outside the pyramid or the limits.
    Area,
    /// An offline credit on a record whose terms forbid offline use.
    Offline,
    /// A link no tile can reach and that is not marked as the fallback.
    Reachable,
    /// The chain does not follow the order of the profile.
    Order,
    /// A viewer hid or dropped the credit of a source it used.
    Credits,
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
        Self::Generic,
        Self::Kind,
        Self::Matrix,
        Self::Area,
        Self::Offline,
        Self::Reachable,
        Self::Order,
        Self::Credits,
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
            Self::Generic => "generic",
            Self::Kind => "kind",
            Self::Matrix => "matrix",
            Self::Area => "area",
            Self::Offline => "offline",
            Self::Reachable => "reachable",
            Self::Order => "order",
            Self::Credits => "credits",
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
