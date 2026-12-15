//! How long an open may take and how long its failure counts.
//!
//! Pattern: Value object – read from the active profile, never past the floors; the default is shipped data
//! (`catalog/settings.toml`).

use std::sync::LazyLock;
use std::time::Duration;

use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;
use toml::{Table, Value};

/// The declaration file this crate ships.
const CATALOG: &str = include_str!("../../catalog/settings.toml");
const LONGEST_OPEN: Duration = Duration::from_secs(60);
const SHORTEST_BACKOFF: Duration = Duration::from_secs(1);

/// Pattern: Value object – the timing of opening a remote archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenTiming {
    open: Duration,
    backoff: Duration,
}

impl OpenTiming {
    /// An open may take `open`; its failure is remembered for `backoff`.
    ///
    /// # Errors
    /// `policy`: `open` is nothing or over 60 s, or `backoff` is under 1 s.
    pub fn within_floors(open: Duration, backoff: Duration) -> Result<Self, Coded<TileCode>> {
        if open.is_zero() || open > LONGEST_OPEN || backoff < SHORTEST_BACKOFF {
            return Err(Coded::new(TileCode::Policy));
        }
        Ok(Self { open, backoff })
    }

    /// How long an open may take.
    #[must_use]
    pub fn open(&self) -> Duration {
        self.open
    }

    /// How long a failed open is remembered.
    #[must_use]
    pub fn backoff(&self) -> Duration {
        self.backoff
    }
}

fn shipped() -> Option<OpenTiming> {
    let file: Table = CATALOG.parse().ok()?;
    let settings = file.get("setting")?.as_array()?;
    let seconds = |name: &str| -> Option<Duration> {
        let key = format!("fs.tiles.open.{name}");
        let entry = settings
            .iter()
            .find(|s| s.get("key").and_then(Value::as_str) == Some(key.as_str()))?;
        let n = entry.get("schema")?.get("default")?.as_integer()?;
        u64::try_from(n).ok().map(Duration::from_secs)
    };
    OpenTiming::within_floors(seconds("seconds")?, seconds("backoff-seconds")?).ok()
}

impl Default for OpenTiming {
    /// # Panics
    /// Never in a built crate: the shipped file is part of it and a test reads it.
    fn default() -> Self {
        static SHIPPED: LazyLock<OpenTiming> = LazyLock::new(|| {
            shipped().expect("the shipped catalog/settings.toml holds the open timing")
        });
        *SHIPPED
    }
}
