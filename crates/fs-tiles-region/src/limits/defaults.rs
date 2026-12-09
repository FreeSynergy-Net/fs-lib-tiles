//! The shipped default, read from `catalog/settings.toml`.
//!
//! Pattern: Adapter – the settings declaration onto the region limit.

use fs_tiles::TileCount;
use toml::{Table, Value};

/// The declaration file this crate ships.
const CATALOG: &str = include_str!("../../catalog/settings.toml");

/// The default; `None` if the declaration is missing or of another type.
pub(super) fn shipped() -> Option<TileCount> {
    let file: Table = CATALOG.parse().ok()?;
    let entry = file
        .get("setting")?
        .as_array()?
        .iter()
        .find(|s| s.get("key").and_then(Value::as_str) == Some("fs.tiles.region.tiles"))?;
    let most = entry.get("schema")?.get("default")?.as_integer()?;
    u64::try_from(most).ok().map(TileCount::new)
}
