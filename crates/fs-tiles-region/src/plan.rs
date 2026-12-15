//! The tiles a download asks for.
//!
//! Pattern: Value object – the ordered area, narrowed to the levels the source has.

use fs_kernel_types::coded::Coded;
use fs_tiles::{Coverage, SourceInfo, TileCode, ZoomRange};

/// `coverage` on the levels `info` says the source has.
///
/// # Errors
/// `empty`: the source has none of the ordered levels.
pub(crate) fn offered(
    coverage: Coverage,
    info: Option<SourceInfo>,
) -> Result<Coverage, Coded<TileCode>> {
    let Some(info) = info else {
        return Ok(coverage);
    };
    let (wanted, has) = (coverage.zooms(), info.zooms());
    let zooms = ZoomRange::new(wanted.min().max(has.min()), wanted.max().min(has.max()))
        .map_err(|_| Coded::new(TileCode::Empty))?;
    Ok(Coverage::new(&coverage.bounds(), zooms))
}
