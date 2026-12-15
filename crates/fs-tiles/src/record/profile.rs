//! The chain profile: the order of the sources of a map, as data.
//!
//! Pattern: Value object + Strategy in a Registry – a chain profile is one KIND of the base `profile` (subject
//! `map-chain` of `fs_interfaces::object::ProfileSubject`, §7a.11): a named, stored list of source names, each with
//! an optional applicability. The order is data, nothing here picks or changes its own profile.

use fs_geo::Bounds;
use fs_interfaces::module::Refusal;
use fs_interfaces::object::{Keyed, Node, ProfileRef, ProfileSubject};
use fs_kernel_types::coded::Coded;

use crate::{ChainBuilt, OpenedSources, SourceName, TileCode, TileId, ZoomRange};

/// Whether a link is a way of getting the tile or the fallback when the ways failed. A closed set of two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkRole {
    /// Asked for tiles in its area and zoom range.
    Primary,
    /// Asked after the others; it may lack an area or a zoom range and is shown as the fallback.
    Fallback,
}

/// Pattern: Specification – where a link applies: an area, a zoom range, both or neither (then everywhere). A tile
/// outside is not asked of the link.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Applicability {
    area: Option<Bounds>,
    zooms: Option<ZoomRange>,
}

impl Applicability {
    /// Everywhere, at every zoom.
    #[must_use]
    pub fn everywhere() -> Self {
        Self::default()
    }

    /// The same, but only inside `area`.
    #[must_use]
    pub fn within(mut self, area: Bounds) -> Self {
        self.area = Some(area);
        self
    }

    /// The same, but only at `zooms`.
    #[must_use]
    pub fn at(mut self, zooms: ZoomRange) -> Self {
        self.zooms = Some(zooms);
        self
    }

    /// Tell it a tile is wanted: whether the link applies there.
    #[must_use]
    pub fn contains(&self, id: TileId) -> bool {
        let _ = id;
        todo!("SC-3")
    }
}

/// Pattern: Value object – one link of a profile: which source, where it applies, in which role.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainLink {
    source: SourceName,
    applies: Applicability,
    role: LinkRole,
}

impl ChainLink {
    /// A link to `source`.
    #[must_use]
    pub fn new(source: SourceName, applies: Applicability, role: LinkRole) -> Self {
        Self {
            source,
            applies,
            role,
        }
    }

    /// The source, by its name in the host's source list.
    #[must_use]
    pub fn source(&self) -> &SourceName {
        &self.source
    }

    /// Where it applies.
    #[must_use]
    pub fn applies(&self) -> &Applicability {
        &self.applies
    }

    /// Its role.
    #[must_use]
    pub fn role(&self) -> LinkRole {
        self.role
    }
}

/// Pattern: Value object + Prototype – a named list of links; a profile may have a template parent (one UI: inherit /
/// own / empty), which the store resolves before this object is made. The default profile is shipped as data (local
/// providers, `world-base`, `osm-regional`, `osm-org-last-resort`); a country package adds its record and one line.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainProfile {
    name: ProfileRef,
    links: Vec<ChainLink>,
}

impl ChainProfile {
    /// The profile `name` with `links`, first asked first.
    ///
    /// # Errors
    /// `policy`: a source twice in one profile.
    pub fn new(name: ProfileRef, links: Vec<ChainLink>) -> Result<Self, Coded<TileCode>> {
        let _ = (name, links);
        todo!("SC-3")
    }

    /// Reads a stored profile of the subject `map-chain`.
    ///
    /// # Errors
    /// `bad-arguments`: a field is missing or does not fit.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn read(node: &Node) -> Result<Self, Refusal> {
        let _ = node;
        todo!("SC-3")
    }

    /// The name of the profile.
    #[must_use]
    pub fn name(&self) -> &ProfileRef {
        &self.name
    }

    /// The links, in the order of the profile.
    #[must_use]
    pub fn links(&self) -> &[ChainLink] {
        &self.links
    }

    /// The links that apply to `id`, in the order of the profile: the order a tile is asked in.
    pub fn applying(&self, id: TileId) -> impl Iterator<Item = &ChainLink> {
        let _ = id;
        std::iter::empty()
    }

    /// Tell the profile to build the chain of `opened`: each link that is open becomes a `Scoped` source in profile
    /// order; a link whose source is not open is left out and reported. The chain stays anonymous (every link asks for
    /// its own key).
    ///
    /// # Errors
    /// `source-unavailable`: no link of the profile is open at all.
    pub fn build(&self, opened: &OpenedSources) -> Result<ChainBuilt, Coded<TileCode>> {
        let _ = opened;
        todo!("SC-3")
    }
}

/// Pattern: Strategy in a Registry – the subject `map-chain` of the profile store: what a chain profile is FOR. It
/// checks a stored profile before the store keeps it.
pub struct ChainSubject;

impl Keyed for ChainSubject {
    fn key(&self) -> &'static str {
        "map-chain"
    }
}

impl ProfileSubject for ChainSubject {
    fn check(&self, profile: &Node) -> Result<(), Refusal> {
        let _ = profile;
        todo!("SC-3")
    }
}
