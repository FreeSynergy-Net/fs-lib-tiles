//! The kinds of tile source and the objects that open them.
//!
//! Pattern: Abstract Factory + Registry – `TileKind` is the CLOSED small set of kinds the catalog may name (one place
//! turns a name into a kind); what OPENS a kind is an object behind [`ReaderKind`], registered by the crate that has the
//! code (`fs-tiles-pmtiles` registers the two PMTiles kinds). A new kind = a new object, no existing file changes.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{Credential, RemoteRules};
use fs_kernel_types::coded::Coded;

use crate::{TileCode, TileLimits, TileSource, TileSourceRecord};

/// The kinds of source a record may name. Closed and small: the one `match` over it is in [`TileKind::name`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// Pattern: Value object – the written name of a kind (`xyz`, `wmts`, `wms`, `vector-tiles`, `pmtiles-file`,
/// `pmtiles-http`), the form in a record file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KindName(String);

impl KindName {
    /// Reads `text`.
    ///
    /// # Errors
    /// `policy`: not the name of a kind.
    pub fn parse(text: &str) -> Result<Self, Coded<TileCode>> {
        let _ = text;
        todo!("SC-3")
    }

    /// The kind this name stands for.
    #[must_use]
    pub fn kind(&self) -> TileKind {
        todo!("SC-3")
    }

    /// The written name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TileKind {
    /// The written name of this kind: the one `match` over the set.
    #[must_use]
    pub fn name(self) -> KindName {
        todo!("SC-3")
    }
}

/// What opening a source needs from the host: all of it data or a port, nothing of it a secret.
pub struct OpenEnv<'a> {
    /// The vault port: a key is asked from it by the id of the source at request time.
    pub credential: &'a dyn Credential,
    /// The rules of a remote request.
    pub rules: &'a RemoteRules,
    /// The limits of tile work.
    pub limits: &'a TileLimits,
}

/// Pattern: Abstract Factory (Strategy) – turns a record of ONE kind into a [`TileSource`]. The record check has
/// already passed; a reader refuses a record of another kind.
#[async_trait]
pub trait ReaderKind: Send + Sync {
    /// The kind this object opens.
    fn kind(&self) -> TileKind;

    /// The source of `record`: a `TileSource` that is `Sourced` by the record (id, terms, reach of the record).
    ///
    /// # Errors
    /// `policy`: a record of another kind; `source-unavailable`: the source could not be opened now (an archive that
    /// is no PMTiles, a service that does not answer its capabilities).
    async fn open(
        &self,
        record: &TileSourceRecord,
        env: &OpenEnv<'_>,
    ) -> Result<Arc<dyn TileSource>, Coded<TileCode>>;
}

/// Pattern: Registry – the readers that are loaded, by kind. A kind without a reader makes a record unusable here,
/// and says so (`source-unavailable`), instead of failing at the first tile.
#[derive(Default)]
pub struct Readers(Vec<Arc<dyn ReaderKind>>);

impl Readers {
    /// No reader is loaded.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same registry with `reader`; a second reader of the same kind replaces the first.
    #[must_use]
    pub fn with(self, reader: Arc<dyn ReaderKind>) -> Self {
        let _ = (&self.0, reader);
        todo!("SC-3")
    }

    /// The reader of `kind`, if one is loaded.
    #[must_use]
    pub fn of(&self, kind: TileKind) -> Option<&Arc<dyn ReaderKind>> {
        let _ = kind;
        todo!("SC-3")
    }

    /// Tell the registry to open `record` with the reader of its kind.
    ///
    /// # Errors
    /// `source-unavailable`: no reader of the kind is loaded; the refusals of the reader.
    pub async fn open(
        &self,
        record: &TileSourceRecord,
        env: &OpenEnv<'_>,
    ) -> Result<Arc<dyn TileSource>, Coded<TileCode>> {
        let _ = (record, env);
        todo!("SC-3")
    }
}
