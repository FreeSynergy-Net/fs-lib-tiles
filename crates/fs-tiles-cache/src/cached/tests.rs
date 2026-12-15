//! The Decorator: hits, a source that is away or no longer has a tile, versions, and terms that forbid caching.
//!
//! Pattern: Test Double (fake source) – a source the test switches around.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use fs_delivery::{DataVersion, Permission, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_tiles::{ByteSize, TileCode, TileData, TileId, TileLimits, TileSource, Zoom};

use crate::store::Shelf;
use crate::{CacheLimits, CachePlace, Cached, TileStore};

const THERE: u8 = 0;
const AWAY: u8 = 1;
const GONE: u8 = 2;
const HUGE: u8 = 3;

/// A source that is there, away, without the tile or answering too much; its version changes if it has one and a
/// read is under way.
struct Fake {
    id: SourceId,
    terms: Terms,
    state: Arc<AtomicU8>,
    asked: Arc<AtomicU32>,
    version: Mutex<Option<&'static str>>,
}

impl Fake {
    fn new(terms: Terms, version: Option<&'static str>) -> Self {
        Self {
            id: SourceId::local("fake").unwrap(),
            terms,
            state: Arc::default(),
            asked: Arc::default(),
            version: Mutex::new(version),
        }
    }
}

impl Sourced for Fake {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        Reach::Provider
    }
}

#[async_trait]
impl TileSource for Fake {
    async fn tile(&self, _: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        match self.state.load(Ordering::SeqCst) {
            AWAY => Err(Coded::new(TileCode::SourceUnavailable)),
            GONE => Ok(None),
            HUGE => Err(Coded::new(TileCode::TooLarge)),
            _ => {
                let mut version = self.version.lock().unwrap();
                let bytes: &[u8] = match *version {
                    Some("v1") => b"v1 bytes",
                    Some(_) => b"v2 bytes",
                    None => b"fresh",
                };
                *version = version.map(|_| "v2");
                Ok(Some(data(bytes)))
            }
        }
    }
    async fn refresh(&self) -> Result<(), Coded<TileCode>> {
        match self.state.load(Ordering::SeqCst) {
            AWAY => Err(Coded::new(TileCode::SourceUnavailable)),
            _ => Ok(()),
        }
    }
    fn version(&self) -> Option<DataVersion> {
        self.version
            .lock()
            .unwrap()
            .map(|v| DataVersion::parse(v).unwrap())
    }
}

fn allowed() -> Terms {
    Terms::new(
        Permission::Allowed,
        Permission::Forbidden,
        Permission::Forbidden,
    )
}

fn offline() -> Terms {
    Terms::new(
        Permission::Allowed,
        Permission::Allowed,
        Permission::Forbidden,
    )
}

fn data(bytes: &[u8]) -> TileData {
    TileData::within(bytes, &TileLimits::default()).unwrap()
}

fn id(x: u32) -> TileId {
    TileId::new(Zoom::new(2, &TileLimits::default()).unwrap(), x, 1).unwrap()
}

fn store(keep: Option<Duration>) -> (tempfile::TempDir, Arc<TileStore>) {
    let d = tempfile::tempdir().unwrap();
    let limits = CacheLimits::new(ByteSize::new(1000), keep);
    let store = TileStore::open(
        CachePlace::new(d.path().join("cache")).unwrap(),
        limits,
        &TileLimits::default(),
    )
    .unwrap();
    (d, Arc::new(store))
}

/// Puts `old` as the tile of the fake source, stored long ago.
fn long_ago(store: &TileStore, source: &Fake) {
    let filed = Shelf::of(source.id.cache_key(), None);
    store.put_at(filed, id(1), &data(b"old"), 1000).unwrap();
}

async fn read(source: &dyn TileSource, x: u32) -> Vec<u8> {
    source
        .tile(id(x))
        .await
        .unwrap()
        .unwrap()
        .as_bytes()
        .to_vec()
}

#[tokio::test]
async fn the_second_time_comes_from_the_cache() {
    let (_d, c) = store(None);
    let fake = Fake::new(allowed(), None);
    let asked = fake.asked.clone();
    let cached = Cached::new(fake, c.clone());
    assert_eq!(read(&cached, 1).await, b"fresh");
    assert_eq!(read(&cached, 1).await, b"fresh");
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    assert_eq!(c.stats().entries(), 1);
}

#[tokio::test]
async fn terms_that_forbid_caching_leave_the_store_untouched() {
    let (d, c) = store(None);
    let fake = Fake::new(Terms::default(), Some("v2"));
    long_ago(&c, &fake);
    let before = c.stats();
    let (asked, state) = (fake.asked.clone(), fake.state.clone());
    let cached = Cached::new(fake, c.clone());
    for _ in 0..2 {
        assert_eq!(read(&cached, 1).await, b"v2 bytes");
    }
    assert_eq!(asked.load(Ordering::SeqCst), 2);
    // Nothing old is handed out for it either.
    state.store(AWAY, Ordering::SeqCst);
    assert!(cached.tile(id(1)).await.is_err());
    assert_eq!(c.stats(), before);
    assert!(!d.path().join("cache/versions").exists());
}

#[tokio::test]
async fn an_old_tile_stays_until_a_fetch_replaced_it() {
    let (_d, c) = store(Some(Duration::from_secs(100)));
    let fake = Fake::new(offline(), None);
    long_ago(&c, &fake);
    let state = fake.state.clone();
    state.store(AWAY, Ordering::SeqCst);
    let cached = Cached::new(fake, c.clone());
    // The source is away: better an old tile than none, and it is still there afterwards.
    for _ in 0..2 {
        assert_eq!(read(&cached, 1).await, b"old");
    }
    // Nothing old to fall back on: the failure shows.
    assert!(cached.tile(id(0)).await.is_err());
    // A source that answers too much is not covered up.
    state.store(HUGE, Ordering::SeqCst);
    let e = cached.tile(id(1)).await.unwrap_err();
    assert_eq!(e.code(), TileCode::TooLarge);
    // Back: the fetch replaces it.
    state.store(THERE, Ordering::SeqCst);
    assert_eq!(read(&cached, 1).await, b"fresh");
    assert_eq!(c.stats().hits(), 0);
    assert_eq!(read(&cached, 1).await, b"fresh");
    assert_eq!(c.stats().hits(), 1);
}

#[tokio::test]
async fn the_keep_time_a_source_asks_is_honoured() {
    let (_d, c) = store(Some(Duration::from_secs(1)));
    let century = Duration::from_hours(876_000);
    let fake = Fake::new(allowed().with_min_keep(century), None);
    long_ago(&c, &fake);
    let asked = fake.asked.clone();
    let cached = Cached::new(fake, c);
    assert_eq!(read(&cached, 1).await, b"old");
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_tile_the_source_no_longer_has_is_forgotten() {
    let (_d, c) = store(Some(Duration::from_secs(100)));
    let fake = Fake::new(allowed(), None);
    long_ago(&c, &fake);
    fake.state.store(GONE, Ordering::SeqCst);
    let cached = Cached::new(fake, c.clone());
    assert_eq!(cached.tile(id(1)).await.unwrap(), None);
    assert_eq!(c.stats().entries(), 0);
}

#[tokio::test]
async fn a_read_under_way_when_the_archive_changes_is_not_kept_for_the_new_version() {
    let (_d, c) = store(None);
    let cached = Cached::new(Fake::new(allowed(), Some("v1")), c.clone());
    assert_eq!(read(&cached, 1).await, b"v1 bytes");
    assert_eq!(c.stats().entries(), 0);
    assert_eq!(read(&cached, 1).await, b"v2 bytes");
    assert_eq!(c.stats().entries(), 1);
    assert_eq!(read(&cached, 1).await, b"v2 bytes");
    assert_eq!(c.stats().hits(), 1);
}

#[tokio::test]
async fn without_offline_use_no_copy_answers_for_a_source_that_does_not() {
    // Past its time, and (no keep time) still fresh: neither stands in for a source that is away.
    for keep in [Some(Duration::from_secs(100)), None] {
        let (_d, c) = store(keep);
        let fake = Fake::new(allowed(), None);
        long_ago(&c, &fake);
        fake.state.store(AWAY, Ordering::SeqCst);
        let cached = Cached::new(fake, c.clone());
        let e = cached.tile(id(1)).await.unwrap_err();
        assert_eq!(e.code(), TileCode::SourceUnavailable);
        assert_eq!(c.stats().entries(), 1);
    }
}
