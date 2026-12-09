//! A place or a folder in it that others can reach is refused.
//!
//! Pattern: Specification – each test is one promise of the store.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

use fs_tiles::{TileCode, TileLimits};

use super::{id, open, shelf, tile};
use crate::{CacheLimits, CachePlace, TileStore};

fn mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn mode_of(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o777
}

fn refusal(dir: &Path) -> Option<TileCode> {
    let place = CachePlace::new(dir).unwrap();
    TileStore::open(place, CacheLimits::default(), &TileLimits::default())
        .err()
        .map(|e| e.code())
}

#[test]
fn a_place_open_to_group_or_others_is_refused_and_left_as_it_is() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().join("cache");
    fs::create_dir(&dir).unwrap();
    for open_bits in [0o755, 0o750, 0o701, 0o770] {
        mode(&dir, open_bits);
        assert_eq!(refusal(&dir), Some(TileCode::CachePlace), "{open_bits:o}");
        assert_eq!(mode_of(&dir), open_bits);
    }
    mode(&dir, 0o700);
    assert_eq!(refusal(&dir), None);
}

#[test]
fn a_link_to_a_private_folder_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let (real, link) = (d.path().join("real"), d.path().join("link"));
    fs::create_dir(&real).unwrap();
    mode(&real, 0o700);
    symlink(&real, &link).unwrap();
    assert_eq!(refusal(&link), Some(TileCode::CachePlace));
    // A slash at the end does not walk through the link.
    let slashed = format!("{}/", link.display());
    assert_eq!(refusal(Path::new(&slashed)), Some(TileCode::CachePlace));
    assert!(CachePlace::new(d.path().join("link/..")).is_err());
}

#[test]
fn a_folder_of_someone_else_is_refused() {
    // Only when the tests do not run as root: `/root` or `/` then belongs to another user.
    if rustix::process::geteuid().as_raw() != 0 {
        assert_eq!(refusal(Path::new("/")), Some(TileCode::CachePlace));
    }
}

#[test]
fn a_folder_inside_that_others_can_reach_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().join("cache");
    let (s, at) = (shelf("s"), id(2, 1, 1));
    let c = open(&dir, 1000, None);
    c.put(s, at, &tile(b"kept")).unwrap();
    let inside = dir.join(s.name()).join("2");
    mode(&inside, 0o755);
    // Open store: nothing is read from or written into it.
    assert!(c.fresh(s, at, None).is_none());
    let e = c.put(s, at, &tile(b"new")).unwrap_err();
    assert_eq!(e.code(), TileCode::CachePlace);
    assert_eq!(refusal(&dir), Some(TileCode::CachePlace));
    assert_eq!(mode_of(&inside), 0o755);
}

#[test]
fn a_linked_shelf_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().join("cache");
    drop(open(&dir, 1000, None));
    let elsewhere = d.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    mode(&elsewhere, 0o700);
    symlink(&elsewhere, dir.join(shelf("s").name())).unwrap();
    assert_eq!(refusal(&dir), Some(TileCode::CachePlace));
}
