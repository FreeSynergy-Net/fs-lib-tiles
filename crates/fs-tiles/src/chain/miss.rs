//! How a tile source's failure is read by the chain.
//!
//! Pattern: Strategy – the tile kind's reading of `Failure`: a tile that is simply not there, or a source that failed, goes
//! on to the next source; a tile id the pyramid does not have stops the chain at once (every source would say so).

use fs_delivery::{Failure, NextOrFinal, RefusalReason};

use crate::TileCode;

/// Pattern: Strategy – why one tile source did not give the tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TileMiss {
    /// The source answered "no such tile".
    Absent,
    /// The source failed with this code.
    Failed(TileCode),
}

impl Failure for TileMiss {
    fn verdict(&self) -> NextOrFinal {
        match self {
            Self::Absent => NextOrFinal::Next(RefusalReason::NotFound),
            Self::Failed(TileCode::InvalidTile) => NextOrFinal::Final(RefusalReason::Invalid),
            // A code this crate adds later is a failure of the source, not of the tile: the next one may try.
            Self::Failed(_) => NextOrFinal::Next(RefusalReason::Down),
        }
    }
}
