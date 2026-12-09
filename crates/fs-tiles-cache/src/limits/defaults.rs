//! The shipped defaults, read from `catalog/settings.toml`.
//!
//! Pattern: Adapter – the settings declarations onto [`CacheLimits`].

use std::time::Duration;

use fs_tiles::ByteSize;
use toml::{Table, Value};

use super::CacheLimits;

/// The declaration file this crate ships.
const CATALOG: &str = include_str!("../../catalog/settings.toml");

/// The default of every declaration; `None` if one is missing or of another type.
pub(super) fn shipped() -> Option<CacheLimits> {
    let file: Table = CATALOG.parse().ok()?;
    let settings = file.get("setting")?.as_array()?;
    let default = |name: &str| -> Option<u64> {
        let key = format!("fs.tiles.cache.{name}");
        let entry = settings
            .iter()
            .find(|s| s.get("key").and_then(Value::as_str) == Some(key.as_str()))?;
        u64::try_from(entry.get("schema")?.get("default")?.as_integer()?).ok()
    };
    let keep = Some(default("keep-seconds")?)
        .filter(|seconds| *seconds > 0)
        .map(Duration::from_secs);
    Some(CacheLimits::new(ByteSize::new(default("size")?), keep))
}
