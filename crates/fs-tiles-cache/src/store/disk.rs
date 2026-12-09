//! Disk layout of the cache: paths, entry files, directory scan.
//!
//! Pattern: Adapter – the file system behind the cache index. Each file is an 8-byte little-endian "stored at"
//! timestamp followed by the raw MVT bytes; recency is persisted via the modification time (touched on every hit).
//! Directories are 0700 and files 0600 (on Unix), and every write is a temporary file renamed into place. What does
//! not belong here is skipped.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fs_tiles::{TileCode, TileData, TileLimits};
use fs_types::coded::Coded;

use super::index::Key;
use super::shelf::Shelf;

pub(super) const HEADER: usize = 8;
const FILE_EXT: &str = "mvt";

/// A file system failure as a code; the path stays out of it.
pub(super) fn io(_: io::Error) -> Coded<TileCode> {
    Coded::new(TileCode::Io)
}

pub(super) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub(super) fn path_of(dir: &Path, (filed, z, x, y): Key) -> PathBuf {
    dir.join(filed.name())
        .join(z.to_string())
        .join(x.to_string())
        .join(format!("{y}.{FILE_EXT}"))
}

/// Directories of the cache: this user's alone.
pub(super) fn make_dirs(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

/// The tile of an entry file, never reading more than a tile may be; `None` if gone or damaged.
pub(super) fn read_tile(path: &Path, limits: &TileLimits) -> Option<TileData> {
    let most = HEADER as u64 + limits.tile_bytes().bytes();
    let mut data = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(most + 1)
        .read_to_end(&mut data)
        .ok()?;
    (data.len() >= HEADER)
        .then(|| data.split_off(HEADER))
        .and_then(|tile| TileData::within(tile, limits).ok())
}

/// Entries below a directory: a stray file where a directory belongs holds nothing.
fn entries(path: &Path) -> Vec<fs::DirEntry> {
    fs::read_dir(path).map_or_else(|_| Vec::new(), |d| d.flatten().collect())
}

fn read_stored_at(path: &Path) -> Option<u64> {
    let mut bytes = [0_u8; HEADER];
    fs::File::open(path).ok()?.read_exact(&mut bytes).ok()?;
    Some(u64::from_le_bytes(bytes))
}

/// Refreshes the modification time (the order of use survives restarts).
pub(super) fn touch(path: &Path) {
    if let Ok(file) = fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// Atomic write for this user alone: a temporary file beside `path`, then renamed.
pub(super) fn write_private(counter: &AtomicU64, path: &Path, parts: &[&[u8]]) -> io::Result<()> {
    let number = counter.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".tmp-{}-{number}", std::process::id()));
    let written = write_new(&tmp, parts).and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

fn write_new(path: &Path, parts: &[&[u8]]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    for part in parts {
        file.write_all(part)?;
    }
    file.sync_data().ok();
    Ok(())
}

/// One entry file found on disk.
pub(super) struct Found {
    pub(super) used: SystemTime,
    pub(super) key: Key,
    pub(super) size: u64,
    pub(super) stored_at: u64,
}

fn number<T: std::str::FromStr>(entry: &fs::DirEntry) -> Option<T> {
    entry.file_name().to_str().and_then(|n| n.parse().ok())
}

/// The directories of shelves below `dir`.
pub(super) fn shelves(dir: &Path) -> io::Result<Vec<(Shelf, PathBuf)>> {
    Ok(fs::read_dir(dir)?
        .flatten()
        .filter_map(|e| Some((Shelf::named(e.file_name().to_str()?)?, e.path())))
        .collect())
}

/// Scans the cache directory; left-over temporary files and truncated entries are removed.
pub(super) fn scan(dir: &Path) -> io::Result<Vec<Found>> {
    let mut found = Vec::new();
    for (filed, path) in shelves(dir)? {
        for z in entries(&path) {
            let Some(zv) = number::<u8>(&z) else { continue };
            for x in entries(&z.path()) {
                let Some(xv) = number::<u32>(&x) else {
                    continue;
                };
                for file in entries(&x.path()) {
                    found.extend(scan_file(&file, (filed, zv, xv)));
                }
            }
        }
    }
    Ok(found)
}

fn scan_file(file: &fs::DirEntry, (filed, z, x): (Shelf, u8, u32)) -> Option<Found> {
    let path = file.path();
    let name = file.file_name();
    let name = name.to_string_lossy();
    if name.starts_with(".tmp-") {
        let _ = fs::remove_file(&path);
        return None;
    }
    let y = name
        .strip_suffix(&format!(".{FILE_EXT}"))?
        .parse::<u32>()
        .ok()?;
    let metadata = file.metadata().ok()?;
    if metadata.len() < HEADER as u64 {
        let _ = fs::remove_file(&path);
        return None;
    }
    Some(Found {
        used: metadata.modified().unwrap_or(UNIX_EPOCH),
        key: (filed, z, x, y),
        size: metadata.len(),
        stored_at: read_stored_at(&path).unwrap_or(0),
    })
}
