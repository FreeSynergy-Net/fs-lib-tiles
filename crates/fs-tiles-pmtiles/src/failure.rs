//! One kind of failure on both sides of the foreign reader.
//!
//! Pattern: Adapter – our codes travel through its error type and come back as they were; its own failures become
//! codes here and nowhere else. No text of an address or a path is taken over.

use std::error::Error;
use std::fmt;
use std::io;

use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;
use pmtiles::PmtError;

/// Our failure inside an error of the foreign reader.
#[derive(Debug)]
struct Carried(Coded<TileCode>);

impl fmt::Display for Carried {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.clone().erase())
    }
}

impl Error for Carried {}

/// `failure` as the reader passes it on.
pub(crate) fn carried(failure: Coded<TileCode>) -> PmtError {
    // The reader treats a changed source on its own.
    if failure.code() == TileCode::SourceModified {
        return PmtError::SourceModified;
    }
    PmtError::Reading(io::Error::other(Carried(failure)))
}

/// What the reader reports, as our code.
pub(crate) fn coded(error: &PmtError) -> Coded<TileCode> {
    let code = match error {
        PmtError::Reading(e) => match e.get_ref().and_then(|e| e.downcast_ref::<Carried>()) {
            Some(carried) => return carried.0.clone(),
            None => TileCode::Io,
        },
        PmtError::SourceModified => TileCode::SourceModified,
        PmtError::UnsupportedCompression(_) | PmtError::InvalidCompression => {
            TileCode::ArchiveCompression
        }
        PmtError::UnexpectedNumberOfBytesReturned(..) => TileCode::SourceUnavailable,
        PmtError::InvalidCoordinate(..) | PmtError::InvalidTileId(_) => TileCode::InvalidTile,
        // Everything else says: this is no archive we can serve.
        _ => TileCode::ArchiveKind,
    };
    Coded::new(code)
}
