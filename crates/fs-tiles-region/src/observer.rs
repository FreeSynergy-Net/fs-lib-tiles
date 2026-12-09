//! Progress of a download.
//!
//! Pattern: Observer – told after every tile; its answer says whether to go on.

use fs_tiles::{ByteSize, TileCount};

/// Pattern: Value object – where a download stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub(crate) done: u64,
    pub(crate) total: u64,
    pub(crate) missing: u64,
    pub(crate) bytes: u64,
}

impl Progress {
    /// Tiles asked for so far.
    #[must_use]
    pub fn done(&self) -> TileCount {
        TileCount::new(self.done)
    }

    /// Tiles in all.
    #[must_use]
    pub fn total(&self) -> TileCount {
        TileCount::new(self.total)
    }

    /// Tiles the source did not have.
    #[must_use]
    pub fn missing(&self) -> TileCount {
        TileCount::new(self.missing)
    }

    /// Bytes of the tiles so far, unpacked.
    #[must_use]
    pub fn bytes(&self) -> ByteSize {
        ByteSize::new(self.bytes)
    }
}

/// Whether a download goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    /// Go on.
    On,
    /// Stop; nothing of the package stays.
    Stop,
}

/// Pattern: Observer – told after every tile; answers whether to go on.
pub trait ProgressObserver {
    /// One more tile is dealt with.
    fn progressed(&mut self, progress: &Progress) -> Carry;
}
