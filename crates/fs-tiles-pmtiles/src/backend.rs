//! The foreign reader's way to bytes.
//!
//! Pattern: Adapter – `AsyncBackend` over [`RangeRead`]; no implementor is trusted to keep to the length asked.

use std::num::NonZeroU32;
use std::sync::Arc;

use bytes::Bytes;
use fs_delivery::ByteRange;
use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;
use pmtiles::{AsyncBackend, BackendResponse, PmtResult};

use crate::RangeRead;
use crate::failure::carried;

/// One [`RangeRead`] as the reader wants it.
pub(crate) struct RangeBackend<R>(pub(crate) Arc<R>);

impl<R: RangeRead> AsyncBackend for RangeBackend<R> {
    async fn read(&self, offset: u64, length: usize) -> PmtResult<BackendResponse> {
        let refused = |code| carried(Coded::new(code));
        // A read of no bytes asks for nothing.
        if length == 0 {
            return Ok(BackendResponse {
                bytes: Bytes::new(),
                data_version_string: None,
            });
        }
        let asked = u32::try_from(length)
            .ok()
            .and_then(NonZeroU32::new)
            .ok_or_else(|| refused(TileCode::TooLarge))?;
        let range = ByteRange::new(offset, asked).map_err(|_| refused(TileCode::ArchiveKind))?;
        let answer = self.0.read(range).await.map_err(carried)?;
        if answer.as_bytes().len() > length {
            return Err(refused(TileCode::TooLarge));
        }
        Ok(BackendResponse {
            bytes: Bytes::copy_from_slice(answer.as_bytes()),
            data_version_string: answer.version().map(|v| v.as_wire().to_owned()),
        })
    }
}
