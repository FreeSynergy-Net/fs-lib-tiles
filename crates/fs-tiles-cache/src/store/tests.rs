//! `TileStore`: stats, eviction, size limit, keep time, restart, clear, stray files and rights.
//!
//! Pattern: Specification – each test is one promise of the store.

use std::path::{Path, PathBuf};
use std::time::Duration;

use fs_delivery::{DataVersion, SourceId};
use fs_tiles::{ByteSize, TileData, TileId, TileLimitValues, TileLimits, Zoom};

#[cfg(unix)]
mod private;

use super::Shelf;
use crate::{CacheLimits, CachePlace, TileStore};

/// A temporary folder of this user alone, as a cache wants it.
fn private_dir() -> tempfile::TempDir {
    #[cfg_attr(not(unix), allow(unused_mut))] // only Unix sets rights on it
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    builder.tempdir().unwrap()
}

pub(super) fn open(dir: &Path, max: u64, keep: Option<Duration>) -> TileStore {
    let limits = CacheLimits::new(ByteSize::new(max), keep);
    TileStore::open(
        CachePlace::new(dir).unwrap(),
        limits,
        &TileLimits::default(),
    )
    .unwrap()
}

fn store(max: u64) -> (tempfile::TempDir, TileStore) {
    let dir = private_dir();
    let store = open(dir.path(), max, None);
    (dir, store)
}

fn shelf(name: &str) -> Shelf {
    Shelf::of(SourceId::local(name).unwrap().cache_key(), None)
}

pub(super) fn id(z: u8, x: u32, y: u32) -> TileId {
    TileId::new(Zoom::new(z, &TileLimits::default()).unwrap(), x, y).unwrap()
}

pub(super) fn tile(bytes: &[u8]) -> TileData {
    TileData::within(bytes, &TileLimits::default()).unwrap()
}

/// Bytes of all files below `path`.
pub(super) fn disk_bytes(path: &Path) -> u64 {
    let Ok(read) = std::fs::read_dir(path) else {
        return 0;
    };
    read.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => disk_bytes(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

fn file_of(dir: &Path, filed: Shelf, z: u8, x: u32, y: u32) -> PathBuf {
    super::disk::path_of(dir, (filed, z, x, y))
}

#[test]
fn put_get_and_stats() {
    let (_d, c) = store(1000);
    let (s, at) = (shelf("s"), id(1, 0, 0));
    assert!(c.fresh(s, at, None).is_none());
    assert!(c.put(s, at, &tile(b"hello")).unwrap());
    assert_eq!(c.fresh(s, at, None).unwrap().as_bytes(), b"hello");
    assert!(
        c.fresh(shelf("other"), at, None).is_none(),
        "keyed by source"
    );
    let stats = c.stats();
    assert_eq!(
        (stats.entries(), stats.hits(), stats.misses(), stats.size()),
        (1, 1, 2, ByteSize::new(13))
    );
}

#[test]
fn evicts_least_recently_used() {
    // Each entry is 8 + 12 = 20 bytes; the limit holds 3.
    let (d, c) = store(60);
    let s = shelf("s");
    for x in 0..3 {
        c.put(s, id(5, x, 0), &tile(&[0; 12])).unwrap();
    }
    assert!(c.fresh(s, id(5, 0, 0), None).is_some()); // 0 used: 1 is the oldest
    c.put(s, id(5, 3, 0), &tile(&[0; 12])).unwrap();
    assert!(c.fresh(s, id(5, 1, 0), None).is_none());
    for x in [0, 2, 3] {
        assert!(c.fresh(s, id(5, x, 0), None).is_some());
    }
    assert_eq!(c.stats().evictions(), 1);
    assert_eq!(disk_bytes(d.path()), 60);
    c.resize(ByteSize::new(20));
    assert_eq!((c.stats().entries(), disk_bytes(d.path())), (1, 20));
    assert_eq!(c.stats().limit(), ByteSize::new(20));
}

#[test]
fn an_oversized_tile_is_not_stored() {
    let (_d, c) = store(10);
    assert!(!c.put(shelf("s"), id(0, 0, 0), &tile(&[0; 100])).unwrap());
    assert_eq!(c.stats().size(), ByteSize::new(0));
}

#[test]
fn a_tile_over_the_tile_limit_is_not_stored() {
    let looser = TileLimits::within_ceilings(TileLimitValues {
        tile_bytes: 16 * 1024 * 1024,
        directory_bytes: 1,
        directory_budget: 1,
        in_flight: 1,
        max_zoom: 22,
    })
    .unwrap();
    let size = usize::try_from(TileLimits::default().tile_bytes().bytes()).unwrap() + 1;
    let large = TileData::within(vec![0; size], &looser).unwrap();
    let (d, c) = store(1 << 30);
    assert!(!c.put(shelf("big"), id(1, 0, 0), &large).unwrap());
    assert_eq!((c.stats().entries(), disk_bytes(d.path())), (0, 0));
}

#[test]
fn a_tile_past_its_keep_time_is_a_miss_and_stays() {
    let (d, c) = store(1000);
    let keep = Some(Duration::from_secs(100));
    let (s, at) = (shelf("s"), id(0, 0, 0));
    c.put_at(s, at, &tile(b"x"), 1000).unwrap();
    assert!(c.fresh_at(s, at, keep, 1100).is_some());
    assert!(c.fresh_at(s, at, keep, 1101).is_none());
    assert_eq!(c.stats().expired(), 1);
    // It stays until a fetch replaced it.
    assert_eq!(c.stale(s, at).unwrap().as_bytes(), b"x");
    assert!(disk_bytes(d.path()) > 0);
    c.put_at(s, at, &tile(b"new"), 1101).unwrap();
    assert_eq!(c.fresh_at(s, at, keep, 1101).unwrap().as_bytes(), b"new");
    c.forget(s, at);
    assert!(c.stale(s, at).is_none());
    assert_eq!(disk_bytes(d.path()), 0);
}

#[test]
fn survives_restart_and_a_lowered_limit() {
    let d = private_dir();
    let s = shelf("s");
    {
        let c = open(d.path(), 1000, None);
        for x in 0..5 {
            c.put(s, id(5, x, 0), &tile(&[7; 12])).unwrap();
            std::thread::sleep(Duration::from_millis(15)); // distinct modification times
        }
    }
    let c = open(d.path(), 45, None); // room for 2
    assert_eq!(c.stats().entries(), 2);
    assert!(c.fresh(s, id(5, 4, 0), None).is_some());
    assert!(c.fresh(s, id(5, 3, 0), None).is_some());
    assert!(c.fresh(s, id(5, 0, 0), None).is_none());
}

#[test]
fn a_damaged_or_grown_file_is_forgotten() {
    let (d, c) = store(1 << 30);
    let (s, at) = (shelf("s"), id(2, 1, 1));
    for content in [vec![1_u8; 3], vec![1_u8; 9 * 1024 * 1024]] {
        c.put(s, at, &tile(b"x")).unwrap();
        std::fs::write(file_of(d.path(), s, 2, 1, 1), content).unwrap();
        assert!(c.fresh(s, at, None).is_none());
        assert_eq!(c.stats().entries(), 0);
    }
}

#[test]
fn clear_empties_the_cache_and_leaves_what_it_did_not_make() {
    let (d, c) = store(1000);
    let source = SourceId::local("s").unwrap().cache_key();
    c.put(shelf("s"), id(1, 1, 1), &tile(b"abc")).unwrap();
    c.remember_version(source, &DataVersion::parse("v1").unwrap());
    std::fs::create_dir(d.path().join("mine")).unwrap();
    std::fs::write(d.path().join("mine").join("letter"), "keep").unwrap();
    c.clear().unwrap();
    assert_eq!((c.stats().entries(), disk_bytes(d.path())), (0, 4));
    assert!(c.known_version(source).is_none());
}

#[test]
fn a_version_note_outlives_the_program_and_garbage_is_no_version() {
    let d = private_dir();
    let source = SourceId::local("s").unwrap().cache_key();
    let v1 = DataVersion::parse("\"v1\"").unwrap();
    open(d.path(), 1000, None).remember_version(source, &v1);
    assert_eq!(open(d.path(), 1000, None).known_version(source), Some(v1));
    let notes = d.path().join("versions");
    let note = std::fs::read_dir(notes).unwrap().next().unwrap().unwrap();
    std::fs::write(note.path(), [0_u8; 5000]).unwrap();
    assert!(open(d.path(), 1000, None).known_version(source).is_none());
}

#[test]
fn a_stray_file_stops_nothing() {
    let d = private_dir();
    let s = shelf("s");
    open(d.path(), 1000, None)
        .put(s, id(2, 1, 1), &tile(b"kept"))
        .unwrap();
    let source = d.path().join(s.name());
    std::fs::write(d.path().join("notes.txt"), "x").unwrap();
    std::fs::write(d.path().join("00000000000000ff"), "x").unwrap();
    std::fs::write(d.path().join("f".repeat(64)), "x").unwrap();
    std::fs::write(source.join("3"), "x").unwrap();
    std::fs::write(source.join("2").join("7"), "x").unwrap();
    std::fs::write(source.join("2").join("1").join("junk"), "x").unwrap();
    let c = open(d.path(), 1000, None);
    assert_eq!(c.fresh(s, id(2, 1, 1), None).unwrap().as_bytes(), b"kept");
    assert_eq!(c.stats().entries(), 1);
}

#[cfg(unix)]
#[test]
fn the_cache_is_for_this_user_alone() {
    use std::os::unix::fs::PermissionsExt;
    let d = private_dir();
    let dir = d.path().join("cache");
    let c = open(&dir, 1000, None);
    let s = shelf("s");
    c.put(s, id(2, 1, 1), &tile(b"x")).unwrap();
    let source = SourceId::local("s").unwrap().cache_key();
    c.remember_version(source, &DataVersion::parse("v1").unwrap());
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let file = file_of(&dir, s, 2, 1, 1);
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(file.parent().unwrap()), 0o700);
    assert_eq!(mode(&file), 0o600);
    let notes = dir.join("versions");
    assert_eq!(mode(&notes), 0o700);
    for note in std::fs::read_dir(notes).unwrap() {
        assert_eq!(mode(&note.unwrap().path()), 0o600);
    }
}

#[test]
fn a_relative_place_is_refused() {
    assert!(CachePlace::new("cache").is_err());
}

/// The shipped limits with a tile of at most `tile_bytes`.
fn tiles_of(tile_bytes: u64) -> TileLimits {
    TileLimits::within_ceilings(TileLimitValues {
        tile_bytes,
        directory_bytes: 1,
        directory_budget: 1,
        in_flight: 1,
        max_zoom: 22,
    })
    .unwrap()
}

#[test]
fn a_file_over_the_active_limit_is_missing_and_removed() {
    let d = private_dir();
    let (s, at) = (shelf("s"), id(2, 1, 1));
    let file = file_of(d.path(), s, 2, 1, 1);
    let strict = |dir: &Path| {
        let place = CachePlace::new(dir).unwrap();
        TileStore::open(place, CacheLimits::default(), &tiles_of(4)).unwrap()
    };
    // Written under a looser profile: gone when the store opens under a stricter one.
    open(d.path(), 1000, None)
        .put(s, at, &tile(b"12345"))
        .unwrap();
    assert_eq!(strict(d.path()).stats().entries(), 0);
    assert!(!file.exists());
    // Changed on disk under an open store: a miss, fresh or stale, and gone.
    let c = strict(d.path());
    assert!(!c.put(s, at, &tile(b"12345")).unwrap());
    for old in [false, true] {
        assert!(c.put(s, at, &tile(b"1234")).unwrap());
        std::fs::write(&file, [0_u8; 13]).unwrap();
        let answer = if old {
            c.stale(s, at)
        } else {
            c.fresh(s, at, None)
        };
        assert!(answer.is_none());
        assert_eq!(c.stats().entries(), 0);
        assert!(!file.exists());
    }
}
