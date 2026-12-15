//! The hostile archives and the code each is refused with.
//!
//! Pattern: Builder (test data) – plus a Decorator that answers a later read at offset 0 with other bytes.

use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use fs_delivery::{ByteRange, RangeAnswer, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_tiles::{TileCode, TileId, TileLimits, TileSource, Zoom};

use super::Serve;
use crate::testutil::{archive, big_directory, brotli, directory, gzip, leaf_at_zero};
use crate::{PmtilesArchive, RangeRead};

// As numbered in the PMTiles header.
const NONE: u8 = 1;
const GZIP: u8 = 2;
const BROTLI: u8 = 3;
const ZSTD: u8 = 4;
const MVT: u8 = 1;
const PNG: u8 = 2;

/// The bytes of an archive, and what a later read at offset 0 gets instead.
type Archive = (Vec<u8>, Option<Vec<u8>>);

/// One hostile archive and the code it is refused with.
#[derive(Clone, Copy)]
pub(super) struct Case {
    pub(super) id: &'static str,
    code: TileCode,
    build: fn() -> Archive,
}

fn one_tile(kinds: [u8; 3], tile: &[u8]) -> Archive {
    let root = directory(1, tile.len() as u64);
    let bytes = archive(kinds, &root, &[], tile, tile.len() as u64);
    (bytes, None)
}

fn with_leaf(leaf: &[u8]) -> Archive {
    let root = gzip(&directory(0, leaf.len() as u64));
    (archive([GZIP, NONE, MVT], &root, leaf, b"x", 1), None)
}

fn tile_bomb() -> Archive {
    one_tile([NONE, GZIP, MVT], &gzip(&vec![0; (8 << 20) + 1]))
}

fn root_bomb() -> Archive {
    let root = brotli(&vec![0; 8 << 20]);
    (archive([BROTLI, NONE, MVT], &root, &[], b"x", 1), None)
}

fn leaf_bomb() -> Archive {
    with_leaf(&gzip(&vec![0; 64 << 20]))
}

fn big_leaf() -> Archive {
    with_leaf(&gzip(&big_directory((4 << 20) + 8)))
}

fn bomb_at_zero() -> Archive {
    let bomb = gzip(&vec![0; 64 << 20]);
    (leaf_at_zero(bomb.len() as u64), Some(bomb))
}

fn gigabyte_entry() -> Archive {
    let claimed = 1 << 30;
    let root = directory(1, claimed);
    (archive([NONE, NONE, MVT], &root, &[], b"x", claimed), None)
}

fn zstd_directories() -> Archive {
    one_tile([ZSTD, NONE, MVT], b"x")
}

fn zstd_tiles() -> Archive {
    one_tile([NONE, ZSTD, MVT], b"x")
}

fn unknown_compression() -> Archive {
    one_tile([NONE, 0, MVT], b"x")
}

fn pictures() -> Archive {
    one_tile([NONE, NONE, PNG], b"x")
}

macro_rules! case {
    ($id:literal, $code:ident, $build:ident) => {
        Case {
            id: $id,
            code: TileCode::$code,
            build: $build,
        }
    };
}

pub(super) const CASES: &[Case] = &[
    case!("hostile.tile-bomb", TooLarge, tile_bomb),
    case!("hostile.root-bomb", TooLarge, root_bomb),
    case!("hostile.leaf-bomb", TooLarge, leaf_bomb),
    case!("hostile.big-directory", TooLarge, big_leaf),
    case!("hostile.bomb-at-zero", TooLarge, bomb_at_zero),
    case!("hostile.gigabyte-entry", TooLarge, gigabyte_entry),
    case!(
        "hostile.zstd-directories",
        ArchiveCompression,
        zstd_directories
    ),
    case!("hostile.zstd-tiles", ArchiveCompression, zstd_tiles),
    case!(
        "hostile.unknown-compression",
        ArchiveCompression,
        unknown_compression
    ),
    case!("hostile.not-mvt", ArchiveKind, pictures),
];

/// The source under test, lying about offset 0 from the second read of it on.
struct Served {
    inner: Box<dyn RangeRead>,
    later_at_zero: Option<Vec<u8>>,
    opened: AtomicBool,
}

impl Sourced for Served {
    fn id(&self) -> &SourceId {
        self.inner.id()
    }
    fn terms(&self) -> &Terms {
        self.inner.terms()
    }
    fn reach(&self) -> Reach {
        self.inner.reach()
    }
}

#[async_trait]
impl RangeRead for Served {
    async fn read(&self, range: ByteRange) -> Result<RangeAnswer, Coded<TileCode>> {
        if range.offset() == 0
            && self.opened.swap(true, Ordering::SeqCst)
            && let Some(other) = &self.later_at_zero
        {
            let asked = usize::try_from(range.length().get()).unwrap_or(usize::MAX);
            let part = other[..other.len().min(asked)].to_vec();
            return RangeAnswer::within(range, part, None)
                .map_err(|_| Coded::new(TileCode::TooLarge));
        }
        self.inner.read(range).await
    }
}

impl Case {
    /// Whether opening the archive or reading its first tile fails with the code of this case.
    pub(super) async fn is_refused(&self, serve: &Serve) -> bool {
        let (bytes, later_at_zero) = (self.build)();
        let source = Served {
            inner: serve(bytes).await,
            later_at_zero,
            opened: AtomicBool::new(false),
        };
        let limits = TileLimits::default();
        let outcome = match PmtilesArchive::open(source, &limits).await {
            Err(e) => Err(e),
            Ok(archive) => match Zoom::new(0, &limits).and_then(|z| TileId::new(z, 0, 0)) {
                Ok(id) => archive.tile(id).await,
                Err(e) => Err(e),
            },
        };
        matches!(outcome, Err(e) if e.code() == self.code)
    }
}
