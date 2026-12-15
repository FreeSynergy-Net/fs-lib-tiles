//! What a rule of the kit reports (ADR 0057).
//!
//! Pattern: Value object – the catalog of the kit behind `ErrorCode`.

use fs_kernel_types_conformance::{Coded, ErrorCode, Verdict};

/// The promise that was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PmtilesKitCode {
    /// More bytes than asked, or fewer than the archive has.
    Length,
    /// The same range gave another answer.
    Unstable,
    /// A part of a range was not that part of the whole.
    Offset,
    /// The promises of every source are broken.
    Sourced,
    /// A hostile archive was not refused with its code.
    Accepted,
}

impl ErrorCode for PmtilesKitCode {
    const PREFIX: &'static str = "pmtiles-kit-error-";

    const ALL: &'static [Self] = &[
        Self::Length,
        Self::Unstable,
        Self::Offset,
        Self::Sourced,
        Self::Accepted,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Unstable => "unstable",
            Self::Offset => "offset",
            Self::Sourced => "sourced",
            Self::Accepted => "accepted",
        }
    }
}

impl PmtilesKitCode {
    /// Pass when the promise holds, else this code.
    pub(super) fn unless(self, holds: bool) -> Verdict {
        if holds {
            Verdict::Pass
        } else {
            Verdict::Fail(Coded::new(self).erase())
        }
    }
}
