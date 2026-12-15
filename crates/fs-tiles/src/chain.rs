//! Several sources as one.
//!
//! Pattern: Chain of Responsibility – the first source that has the tile wins; a refused id stops the chain.

mod whole;

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{Reach, SourceId, Sourced, Terms};
use fs_interfaces::Capabilities;
use fs_kernel_types::coded::Coded;

use crate::none::no_source;
use crate::{SourceInfo, TileCode, TileData, TileId, TileSource, ZoomRange};

/// Pattern: Chain of Responsibility – the order of the links is data of the host.
pub struct TileChain {
    links: Vec<Arc<dyn TileSource>>,
    id: SourceId,
    terms: Terms,
    reach: Reach,
}

impl TileChain {
    /// The chain of `links`, first asked first.
    #[must_use]
    pub fn new(links: Vec<Arc<dyn TileSource>>) -> Self {
        Self {
            id: whole::id(&links),
            terms: whole::terms(&links),
            reach: links
                .iter()
                .map(|l| l.reach())
                .max()
                .unwrap_or(Reach::Device),
            links,
        }
    }
}

impl Sourced for TileChain {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        self.reach
    }
}

#[async_trait]
impl TileSource for TileChain {
    async fn tile(&self, id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        let mut first_failure = None;
        for link in &self.links {
            match link.tile(id).await {
                Ok(Some(tile)) => return Ok(Some(tile)),
                Ok(None) => {}
                Err(refused) if refused.code() == TileCode::InvalidTile => return Err(refused),
                Err(failure) => {
                    first_failure.get_or_insert(failure);
                }
            }
        }
        first_failure.map_or(Ok(None), Err)
    }

    /// The widest zoom range of the links; no bounds.
    fn info(&self) -> Option<SourceInfo> {
        self.links
            .iter()
            .filter_map(|l| l.info())
            .map(|i| (i.zooms().min(), i.zooms().max()))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .and_then(|(min, max)| ZoomRange::new(min, max).ok())
            .map(|zooms| SourceInfo::new(zooms, None))
    }

    /// `tile.read` if one link offers it, else the reason of the first.
    fn capabilities(&self) -> Capabilities {
        let mut caps = Capabilities::new(format!("tiles:{}", self.id));
        let reports: Vec<_> = self.links.iter().map(|l| l.capabilities()).collect();
        if reports.iter().any(|r| r.is_supported("tile.read")) {
            caps.supported("tile.read");
        } else {
            let why = reports.iter().find_map(|r| r.why_not("tile.read"));
            let reason = why.map_or_else(no_source, |w| w.reason().to_owned());
            caps.unsupported("tile.read", reason);
        }
        caps
    }
}
