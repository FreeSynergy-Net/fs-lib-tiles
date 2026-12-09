//! The directory of one source in one version of its data.
//!
//! Pattern: Value object – a hash nobody can steer: the version is written by a server, and with a weak hash it could
//! pick one that files its tiles as those of another source.

use std::fmt::Write as _;

use fs_delivery::{CacheKey, DataVersion};
use sha2::{Digest, Sha256};

/// Pattern: Value object – what the tiles of one source and version are filed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Shelf([u8; 32]);

impl Shelf {
    pub(crate) fn of(source: CacheKey, version: Option<&DataVersion>) -> Self {
        let mut hash = Sha256::new();
        // The key has a fixed length, so the two parts cannot run into each other.
        hash.update(source.as_bytes());
        if let Some(version) = version {
            hash.update(version.as_wire().as_bytes());
        }
        Self(hash.finalize().into())
    }

    /// The directory name.
    pub(super) fn name(self) -> String {
        hex(&self.0)
    }

    /// The shelf of a directory name; `None` for anything the cache did not make.
    pub(super) fn named(name: &str) -> Option<Self> {
        let digits = name.as_bytes();
        let own = |b: &u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
        if digits.len() != 64 || !digits.iter().all(own) {
            return None;
        }
        let mut bytes = [0_u8; 32];
        for (byte, pair) in bytes.iter_mut().zip(digits.chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
        }
        Some(Self(bytes))
    }
}

/// Lower case hex.
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}
