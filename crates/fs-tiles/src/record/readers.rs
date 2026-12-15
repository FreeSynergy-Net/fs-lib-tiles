//! The objects that open a record into a source.
//!
//! Pattern: Abstract Factory + Registry – a `ReaderKind` turns a record of ONE kind into a `TileSource`, registered by
//! the crate that has the code (`fs-tiles-pmtiles` registers the two PMTiles kinds). A kind without a reader makes a
//! record unusable here and says so, instead of failing at the first tile.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{Credential, RemoteRules};
use fs_kernel_types::coded::Coded;

use super::{TileKind, TileSourceRecord};
use crate::{TileCode, TileLimits, TileSource};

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

/// Pattern: Registry – the readers that are loaded, by kind.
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
    pub fn with(mut self, reader: Arc<dyn ReaderKind>) -> Self {
        self.0.retain(|loaded| loaded.kind() != reader.kind());
        self.0.push(reader);
        self
    }

    /// The reader of `kind`, if one is loaded.
    #[must_use]
    pub fn of(&self, kind: TileKind) -> Option<&Arc<dyn ReaderKind>> {
        self.0.iter().find(|reader| reader.kind() == kind)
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
        match self.of(record.reader_kind()) {
            Some(reader) => reader.open(record, env).await,
            None => Err(Coded::new(TileCode::SourceUnavailable)),
        }
    }
}
