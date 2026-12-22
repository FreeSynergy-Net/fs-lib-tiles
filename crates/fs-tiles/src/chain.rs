//! Several sources as one.
//!
//! Pattern: Adapter over Chain of Responsibility – the order, the questions (scope, terms, reach, status) and the ask
//! loop are `fs_delivery::SourceChain`; only the ask (`TileSource::tile`) and the reading of a failure are tiles'.

mod miss;
mod whole;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_delivery::{
    Answered, ChainOrder, Reach, Refusals, SourceChain, SourceId, Sourced, Terms, Use,
};
use fs_kernel_interfaces::Capabilities;
use fs_kernel_types::coded::Coded;

use self::miss::TileMiss;
use crate::none::no_source;
use crate::scope::tile_want;
use crate::{SourceInfo, TileCode, TileData, TileId, TileLink, TileSource, ZoomRange};

/// What went wrong while asking, kept for the callers of the old API: the first failure, and a final one.
#[derive(Default)]
struct Failures {
    first: Option<Coded<TileCode>>,
    last_word: Option<Coded<TileCode>>,
}

/// Pattern: Adapter – the chain of tile sources; the order of the links is data of the host.
pub struct TileChain {
    chain: SourceChain<TileLink>,
    sources: Vec<Arc<dyn TileSource>>,
    id: SourceId,
    terms: Terms,
    reach: Reach,
}

impl TileChain {
    /// The chain of `links`, first asked first. Every link is host-supplied: it covers everything and has no catalog
    /// entry.
    #[deprecated(
        since = "0.0.1",
        note = "a chain of sources the catalog describes: `TileChain::of_links` with a `ChainOrder`; removed after one release"
    )]
    #[must_use]
    #[allow(
        clippy::needless_pass_by_value,
        reason = "the old public signature stays for one release"
    )]
    pub fn new(links: Vec<Arc<dyn TileSource>>) -> Self {
        let mut taken: Vec<SourceId> = Vec::new();
        let mut made = Vec::new();
        for source in &links {
            let mut link = TileLink::host_supplied(Arc::clone(source));
            if taken.contains(link.id()) {
                // Two links that report one id stay two links: the chain keeps them apart by their place.
                let apart = format!("{} #{}", link.id(), taken.len() + 1);
                if let Ok(apart) = SourceId::local(&apart) {
                    link = link.renamed(apart);
                }
            }
            taken.push(link.id().clone());
            made.push(link);
        }
        Self::of_links(made, ChainOrder::new(taken))
    }

    /// The chain of `links` in `order` (the ids named first, the others after by id).
    #[must_use]
    pub fn of_links(links: Vec<TileLink>, order: ChainOrder) -> Self {
        let sources: Vec<Arc<dyn TileSource>> =
            links.iter().map(|l| Arc::clone(l.source())).collect();
        Self {
            id: whole::id(&sources),
            terms: whole::terms(&sources),
            reach: sources
                .iter()
                .map(|l| l.reach())
                .max()
                .unwrap_or(Reach::Device),
            chain: SourceChain::new(links.into_iter().map(Arc::new).collect(), order),
            sources,
        }
    }

    /// The ids of the order that name no link of this chain: the note that they were ignored.
    #[must_use]
    pub fn ignored(&self) -> &[SourceId] {
        self.chain.ignored()
    }

    /// The tile, and who gave it (the credit goes to `by`; `fallback` says an earlier usable source failed).
    ///
    /// # Errors
    /// Every source of the chain, each with one reason.
    pub async fn answer(&self, id: TileId) -> Result<Answered<TileData>, Refusals> {
        self.ask(id).await.0
    }

    async fn ask(&self, id: TileId) -> (Result<Answered<TileData>, Refusals>, Failures) {
        let failures = Arc::new(Mutex::new(Failures::default()));
        let kept = Arc::clone(&failures);
        let want = tile_want(id, Use::Show, Reach::Network);
        let answer = self
            .chain
            .candidates(&want)
            .first(move |link| {
                let kept = Arc::clone(&kept);
                async move {
                    match link.source().tile(id).await {
                        Ok(Some(tile)) => Ok(tile),
                        Ok(None) => Err(TileMiss::Absent),
                        Err(failure) => {
                            let code = failure.code();
                            let mut kept = kept
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                            if code == TileCode::InvalidTile {
                                kept.last_word.get_or_insert(failure);
                            } else {
                                kept.first.get_or_insert(failure);
                            }
                            Err(TileMiss::Failed(code))
                        }
                    }
                }
            })
            .await;
        let failures = std::mem::take(
            &mut *failures
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        (answer, failures)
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
        let (answer, failures) = self.ask(id).await;
        match answer {
            Ok(answered) => Ok(Some(answered.value)),
            Err(_) => failures.last_word.or(failures.first).map_or(Ok(None), Err),
        }
    }

    /// The widest zoom range of the links; no bounds.
    fn info(&self) -> Option<SourceInfo> {
        self.sources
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
        let reports: Vec<_> = self.sources.iter().map(|l| l.capabilities()).collect();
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
