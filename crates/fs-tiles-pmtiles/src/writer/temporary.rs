//! The hidden file an archive is written into.
//!
//! Pattern: RAII guard – removed when dropped, unless it became the archive.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Temporary(PathBuf);

impl Temporary {
    /// A new, hidden file in the folder of `target`. On Unix only its owner may read it: the package is this person's
    /// (where they looked); a host that shares it widens the rights itself.
    pub(super) fn beside(target: &Path) -> io::Result<(Self, File)> {
        static NUMBER: AtomicU64 = AtomicU64::new(0);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let name = target.file_name().unwrap_or_default().to_string_lossy();
        let path = target.with_file_name(format!(".{name}.{}-{number}.part", std::process::id()));
        // `create_new`: never through a file or link someone left there.
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(&path)?;
        Ok((Self(path), file))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }

    /// Renames it to `target`; on failure it is removed like any other.
    pub(super) fn becomes(self, target: &Path) -> io::Result<()> {
        fs::rename(&self.0, target)
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        // After the rename nothing is there under this name.
        let _ = fs::remove_file(&self.0);
    }
}
