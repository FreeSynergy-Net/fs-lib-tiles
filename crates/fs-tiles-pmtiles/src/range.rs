//! How the bytes of one archive are read.
//!
//! Pattern: Strategy – a file, HTTP, later the delivery chain: the archive reader depends on this trait only.

use async_trait::async_trait;
use fs_delivery::{ByteRange, RangeAnswer, Sourced};
use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;

/// Pattern: Strategy – one way to read byte ranges of ONE archive. Never more bytes than asked; fewer only where the
/// archive ends. A source whose data changed says `source-modified` or answers with another version.
#[async_trait]
pub trait RangeRead: Sourced {
    /// The bytes of `range`.
    ///
    /// # Errors
    /// The source could not answer.
    async fn read(&self, range: ByteRange) -> Result<RangeAnswer, Coded<TileCode>>;
}
