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

use fs_kernel_types::coded::Coded;
use fs_tiles::{TileCode, TileData, TileLimits};

use super::index::Key;
use super::private;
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

/// The longest entry file under `limits`.
fn longest(limits: &TileLimits) -> u64 {
    HEADER as u64 + limits.tile_bytes().bytes()
}

/// The tile of an entry file; `None` if gone, damaged or larger than a tile may be. The length is looked at before
/// anything is read.
pub(super) fn read_tile(path: &Path, limits: &TileLimits) -> Option<TileData> {
    let most = longest(limits);
    let found = fs::symlink_metadata(path).ok()?;
    if !found.is_file() || found.len() > most {
        return None;
    }
    let mut data = Vec::new();
    // It may have grown since: still never more than one byte too many.
    fs::File::open(path)
        .ok()?
        .take(most + 1)
        .read_to_end(&mut data)
        .ok()?;
    (data.len() >= HEADER)
        .then(|| data.split_off(HEADER))
        .and_then(|tile| TileData::within(tile, limits).ok())
}

/// Entries of a folder of the cache, checked before it is opened. A stray file where a folder belongs holds
/// nothing.
fn entries(root: &Path, path: &Path) -> Result<Vec<fs::DirEntry>, Coded<TileCode>> {
    if fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) || !private::open_to_us(root, path)? {
        return Ok(Vec::new());
    }
    Ok(fs::read_dir(path).map_err(io)?.flatten().collect())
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
    // Always a new file, so it has the rights given here.
    let _ = fs::remove_file(path);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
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

/// Scans the cache directory; left-over temporary files, truncated entries and entries too long for a tile of
/// `limits` are removed.
pub(super) fn scan(dir: &Path, limits: &TileLimits) -> Result<Vec<Found>, Coded<TileCode>> {
    let mut found = Vec::new();
    for (filed, path) in shelves(dir).map_err(io)? {
        for z in entries(dir, &path)? {
            let Some(zv) = number::<u8>(&z) else { continue };
            for x in entries(dir, &z.path())? {
                let Some(xv) = number::<u32>(&x) else {
                    continue;
                };
                for file in entries(dir, &x.path())? {
                    found.extend(scan_file(&file, (filed, zv, xv), longest(limits)));
                }
            }
        }
    }
    Ok(found)
}

fn scan_file(file: &fs::DirEntry, (filed, z, x): (Shelf, u8, u32), most: u64) -> Option<Found> {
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
    // A link or anything else that is no file is not an entry.
    if !metadata.is_file() {
        return None;
    }
    if metadata.len() < HEADER as u64 || metadata.len() > most {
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
