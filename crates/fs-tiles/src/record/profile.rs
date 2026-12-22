//! The chain profile of a map: the order of its sources, as data.
//!
//! Pattern: Value object + Strategy in a Registry – a chain profile is one KIND of the base `profile` (subject `map-chain`
//! of `fs_kernel_interfaces::object::ProfileSubject`, §7a.11): a named, stored list of source ids. The order is data; nothing
//! here picks or changes its own profile. The order itself is `fs_delivery::ChainOrder` (the generic part, one for every
//! kind of source); this object only READS it from a stored profile of the tile kind.

use fs_delivery::{ChainOrder, SourceId};
use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_kernel_interfaces::object::{Keyed, Node, ProfileRef, ProfileSubject};

use crate::{TileChain, TileLink};

/// The field of a stored profile that names one source; the order of the fields is the order of the chain.
const SOURCE_FIELD: &str = "source";

/// Pattern: Value object – a named order of tile sources. A profile may have a template parent (one UI: inherit / own /
/// empty), which the store resolves before this object is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainProfile {
    name: ProfileRef,
    order: ChainOrder,
}

impl ChainProfile {
    /// The profile `name` that asks `sources`, first to last.
    ///
    /// # Errors
    /// `bad-arguments`: a source twice in one profile.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn new(name: ProfileRef, sources: Vec<SourceId>) -> Result<Self, Refusal> {
        let twice = sources
            .iter()
            .enumerate()
            .any(|(n, id)| sources[..n].contains(id));
        if twice {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a source stands twice in one chain profile",
            ));
        }
        Ok(Self {
            name,
            order: ChainOrder::new(sources),
        })
    }

    /// Reads a stored profile of the subject `map-chain`: its id is the name, its fields `source` are the order.
    ///
    /// # Errors
    /// `bad-arguments`: a name or a source that does not fit, a source twice. A source given as an address is not read
    /// yet (card).
    #[allow(clippy::result_large_err)]
    pub fn read(node: &Node) -> Result<Self, Refusal> {
        let name = ProfileRef::named(&node.id)?;
        let sources = node
            .values
            .iter()
            .filter(|value| value.path == SOURCE_FIELD)
            .map(|value| {
                SourceId::local(&value.text).map_err(|_| {
                    Refusal::saying(
                        &kinds::BAD_ARGUMENTS,
                        "a source of a chain profile is a local id",
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(name, sources)
    }

    /// The name of the profile.
    #[must_use]
    pub fn name(&self) -> &ProfileRef {
        &self.name
    }

    /// The order of the sources.
    #[must_use]
    pub fn order(&self) -> &ChainOrder {
        &self.order
    }

    /// Tell the profile to build the chain of `links` in its order; a link the profile does not name comes after, by id,
    /// and a name without a link is told by `TileChain::ignored`.
    #[must_use]
    pub fn chain(&self, links: Vec<TileLink>) -> TileChain {
        TileChain::of_links(links, self.order.clone())
    }
}

/// Pattern: Strategy in a Registry – the subject `map-chain` of the profile store: what a chain profile is FOR. It checks
/// a stored profile before the store keeps it.
#[derive(Clone, Copy, Debug, Default)]
pub struct MapChainSubject;

impl Keyed for MapChainSubject {
    fn key(&self) -> &'static str {
        "map-chain"
    }
}

impl ProfileSubject for MapChainSubject {
    fn check(&self, profile: &Node) -> Result<(), Refusal> {
        ChainProfile::read(profile).map(|_| ())
    }
}
