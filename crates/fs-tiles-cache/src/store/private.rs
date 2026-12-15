//! Folders of the cache that nobody else can reach.
//!
//! Pattern: Specification – what a folder of the cache must be. Which tiles a person cached shows where they looked,
//! and tiles of a login source are that person's: a folder that is a link, belongs to someone else or is open to
//! group or others is refused, and never silently changed (it may be shared, or someone else's).

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;

fn refused() -> Coded<TileCode> {
    Coded::new(TileCode::CachePlace)
}

#[cfg(unix)]
// The mask says what is meant: no bit for group or others.
#[allow(clippy::verbose_bit_mask)]
fn reached_by_this_user_alone(_: &Path, found: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    found.uid() == rustix::process::geteuid().as_raw() && found.mode() & 0o077 == 0
}

/// Windows has no mode bits: the folder must lie in the user's own profile. Both are resolved first, as one folder
/// has more than one spelling there (short names such as `RUNNER~1`).
#[cfg(windows)]
fn reached_by_this_user_alone(path: &Path, _: &fs::Metadata) -> bool {
    std::env::var_os("LOCALAPPDATA")
        .and_then(|own| fs::canonicalize(own).ok())
        .zip(fs::canonicalize(path).ok())
        .is_some_and(|(own, path)| path.starts_with(own))
}

#[cfg(not(any(unix, windows)))]
fn reached_by_this_user_alone(_: &Path, _: &fs::Metadata) -> bool {
    false
}

/// `path` is a real folder of this user alone. `Ok(false)`: there is nothing.
fn present(path: &Path) -> Result<bool, Coded<TileCode>> {
    match fs::symlink_metadata(path) {
        // `is_dir` of `symlink_metadata` is false for a link to a folder.
        Ok(found) if found.is_dir() && reached_by_this_user_alone(path, &found) => Ok(true),
        Ok(_) => Err(refused()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(Coded::new(TileCode::Io)),
    }
}

fn create(path: &Path, parents: bool) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(parents);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

/// Checks the folder, or makes it (and with `parents` those above it).
fn ensure(path: &Path, parents: bool) -> Result<(), Coded<TileCode>> {
    if present(path)? {
        return Ok(());
    }
    match create(path, parents) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => Err(Coded::new(TileCode::Io)),
        // Whoever made it meanwhile: it is checked like any other.
        _ if present(path)? => Ok(()),
        _ => Err(Coded::new(TileCode::Io)),
    }
}

/// The folders from `root` down to `dir`, the root first.
fn chain<'a>(root: &Path, dir: &'a Path) -> Vec<&'a Path> {
    let mut folders: Vec<_> = dir
        .ancestors()
        .take_while(|a| a.starts_with(root))
        .collect();
    folders.reverse();
    folders
}

/// Makes `dir` below `root` (or `root` itself), checking every folder on the way.
///
/// # Errors
/// `cache-place`, `io`.
pub(super) fn make(root: &Path, dir: &Path) -> Result<(), Coded<TileCode>> {
    chain(root, dir)
        .into_iter()
        .try_for_each(|folder| ensure(folder, folder == root))
}

/// Whether every folder from `root` to `dir` is there and may be opened.
pub(super) fn open_to_us(root: &Path, dir: &Path) -> Result<bool, Coded<TileCode>> {
    for folder in chain(root, dir) {
        if !present(folder)? {
            return Ok(false);
        }
    }
    Ok(true)
}
