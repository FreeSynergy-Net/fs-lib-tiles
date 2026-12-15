//! The kinds of tile source a record may name.
//!
//! Pattern: Registry key – `TileKind` is the CLOSED small set of kinds the catalog may name; the ONE `match` over it is
//! [`TileKind::name`]. What opens a kind is an object behind `ReaderKind` (see `readers.rs`), so a new kind is a new
//! object and a new entry here, never a growing chain elsewhere.

use fs_kernel_types::coded::Coded;

use crate::TileCode;

/// The kinds of source a record may name. Closed and small: the one `match` over it is in [`TileKind::name`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TileKind {
    /// `{z}/{x}/{y}` image or vector tiles over http.
    Xyz,
    /// A WMTS service (capabilities URL, tile matrix set).
    Wmts,
    /// A WMS service asked in tile-sized requests.
    Wms,
    /// Mapbox vector tiles over http.
    VectorTiles,
    /// A PMTiles archive on the device.
    PmtilesFile,
    /// A PMTiles archive read by range over http.
    PmtilesHttp,
}

impl TileKind {
    /// Every kind, in the order of the catalog.
    pub const ALL: [Self; 6] = [
        Self::Xyz,
        Self::Wmts,
        Self::Wms,
        Self::VectorTiles,
        Self::PmtilesFile,
        Self::PmtilesHttp,
    ];

    /// The written name of this kind: the one `match` over the set.
    #[must_use]
    pub fn name(self) -> KindName {
        KindName(match self {
            Self::Xyz => "xyz",
            Self::Wmts => "wmts",
            Self::Wms => "wms",
            Self::VectorTiles => "vector-tiles",
            Self::PmtilesFile => "pmtiles-file",
            Self::PmtilesHttp => "pmtiles-http",
        })
    }
}

/// Pattern: Value object – the written name of a kind (`xyz`, `wmts`, `wms`, `vector-tiles`, `pmtiles-file`,
/// `pmtiles-http`), the form in a record file. Only [`TileKind::name`] makes one from a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KindName(&'static str);

impl KindName {
    /// Reads `text`.
    ///
    /// # Errors
    /// `policy`: not the name of a kind.
    pub fn parse(text: &str) -> Result<Self, Coded<TileCode>> {
        TileKind::ALL
            .iter()
            .map(|kind| kind.name())
            .find(|name| name.0 == text)
            .ok_or_else(|| Coded::new(TileCode::Policy).with_text("limit", "tile-kind"))
    }

    /// The kind this name stands for.
    #[must_use]
    pub fn kind(&self) -> TileKind {
        TileKind::ALL
            .iter()
            .copied()
            .find(|kind| kind.name() == *self)
            .unwrap_or_else(|| unreachable!("a name is only made from a kind"))
    }

    /// The written name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0
    }
}
