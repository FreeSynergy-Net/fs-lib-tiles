//! A remote archive opened on first use, and again when it changed.
//!
//! Pattern: Proxy + State – stands in for a [`PmtilesArchive`] until its source answers, so a program starts while
//! offline and its local packages and cache keep working. An open that failed is remembered for a while, so a silent
//! host does not make every tile wait. An archive that was replaced is opened again, once per tile that notices.

mod timing;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use async_trait::async_trait;
use fs_delivery::{DataVersion, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::{Coded, ErrorCode};
use fs_tiles::{SourceInfo, TileCode, TileData, TileId, TileLimits, TileSource};

pub use timing::OpenTiming;

use crate::{PmtilesArchive, RangeRead};

/// Pattern: Proxy + State – a [`PmtilesArchive`] that opens when the first tile is asked for.
pub struct Reopening<R: RangeRead + Clone> {
    read: R,
    limits: TileLimits,
    timing: OpenTiming,
    current: Mutex<Option<Arc<PmtilesArchive<R>>>>,
    last_failure: tokio::sync::Mutex<Option<(Instant, TileCode)>>,
}

impl<R: RangeRead + Clone> Reopening<R> {
    /// Nothing is read yet.
    #[must_use]
    pub fn new(read: R, limits: TileLimits, timing: OpenTiming) -> Self {
        Self {
            read,
            limits,
            timing,
            current: Mutex::new(None),
            last_failure: tokio::sync::Mutex::new(None),
        }
    }

    fn current(&self) -> Option<Arc<PmtilesArchive<R>>> {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn replace(&self, archive: Option<Arc<PmtilesArchive<R>>>) {
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = archive;
    }

    /// The open archive. Callers wait for one open at a time, then share its outcome.
    async fn opened(&self) -> Result<Arc<PmtilesArchive<R>>, Coded<TileCode>> {
        if let Some(archive) = self.current() {
            return Ok(archive);
        }
        let mut failure = self.last_failure.lock().await;
        if let Some(archive) = self.current() {
            return Ok(archive);
        }
        if let Some((at, why)) = *failure
            && at.elapsed() < self.timing.backoff()
        {
            let unavailable = Coded::new(TileCode::SourceUnavailable);
            return Err(unavailable.with_text("cause", why.as_str()));
        }
        let open = PmtilesArchive::open(self.read.clone(), &self.limits);
        let outcome = match tokio::time::timeout(self.timing.open(), open).await {
            Ok(outcome) => outcome,
            Err(_) => Err(Coded::new(TileCode::SourceUnavailable)),
        };
        match outcome {
            Ok(archive) => {
                let archive = Arc::new(archive);
                self.replace(Some(archive.clone()));
                *failure = None;
                Ok(archive)
            }
            Err(e) => {
                *failure = Some((Instant::now(), e.code()));
                Err(e)
            }
        }
    }

    /// Forget this reader, unless another caller replaced it already.
    fn outdated(&self, archive: &Arc<PmtilesArchive<R>>) {
        if self.current().is_some_and(|c| Arc::ptr_eq(&c, archive)) {
            self.replace(None);
        }
    }
}

impl<R: RangeRead + Clone> Sourced for Reopening<R> {
    fn id(&self) -> &SourceId {
        self.read.id()
    }
    fn terms(&self) -> &Terms {
        self.read.terms()
    }
    fn reach(&self) -> Reach {
        self.read.reach()
    }
}

#[async_trait]
impl<R: RangeRead + Clone> TileSource for Reopening<R> {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        // An id past the limits reaches nobody.
        if id.zoom() > self.limits.max_zoom() {
            return Err(Coded::new(TileCode::InvalidTile));
        }
        let archive = self.opened().await?;
        match archive.tile(id).await {
            Err(e) if e.code() == TileCode::SourceModified => {
                self.outdated(&archive);
                self.opened().await?.tile(id).await
            }
            other => other,
        }
    }

    fn info(&self) -> Option<SourceInfo> {
        self.current().and_then(|archive| archive.info())
    }

    fn version(&self) -> Option<DataVersion> {
        self.current().and_then(|archive| archive.version())
    }

    async fn refresh(&self) -> Result<(), Coded<TileCode>> {
        self.opened().await.map(|_| ())
    }
}
