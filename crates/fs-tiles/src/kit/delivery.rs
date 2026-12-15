//! The generic kits of `fs-delivery`, run on the tile types.
//!
//! Pattern: Abstract Factory – `TileChainSubject` makes the sources the chain kit asks for out of tile links, so the
//! rows of `fs_delivery::kit::check_chain` run on the chain tile sources are asked through; `check_tile_dimensions`
//! runs `check_dimension` on the area and the zoom dimension.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::kit::{ChainSubject, Spec, check_chain, check_dimension};
use fs_delivery::{
    EndpointTemplate, Reach, RemoteRules, SourceId, SourceKindName, SourceRecord, Sourced, Status,
    Terms,
};
use fs_geo::Bounds;
use fs_kernel_license::LicenseName;
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, ObjectName, Text, TextObject, Translated};
use fs_kernel_types_conformance::Report;

use crate::record::supplied_record;
use crate::scope::{AreaDimension, AskedArea, AskedZoom, ZoomDimension};
use crate::{TileCode, TileData, TileId, TileLimits, TileLink, TileSource, Zoom, ZoomRange};

/// A tile source that has nothing: only what the kit's spec says about it.
struct Described {
    id: SourceId,
    terms: Terms,
    reach: Reach,
}

impl Sourced for Described {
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
impl TileSource for Described {
    async fn tile(&self, _id: TileId) -> Result<Option<TileData>, Coded<TileCode>> {
        Ok(None)
    }
}

/// The record behind a described source: the host-supplied one (terms and reach of the source, so the record agrees),
/// or, for a source that is not verified yet, a draft of a catalogued record that nobody has checked.
fn record_in(source: &Described, status: Status) -> SourceRecord {
    if status != Status::Unverified {
        return supplied_record(&source.terms, source.reach, status);
    }
    let fixed = |what: &str| -> ! { unreachable!("a constant of the kit is valid: {what}") };
    let name = TextObject::new(
        ObjectName::parse("source.kit-draft").unwrap_or_else(|_| fixed("name")),
        Translated::plain(Text::parse("Draft").unwrap_or_else(|_| fixed("text"))),
    );
    let endpoint = EndpointTemplate::parse(
        "https://kit-draft.invalid/{z}/{x}/{y}",
        &RemoteRules::default(),
    )
    .unwrap_or_else(|_| fixed("endpoint"));
    SourceRecord::draft(
        SourceKindName::parse("tile").unwrap_or_else(|_| fixed("kind")),
        name,
        endpoint,
        source.terms.clone(),
        LicenseName::parse("CC-BY-4.0").unwrap_or_else(|_| fixed("licence")),
    )
    .with_reach(source.reach)
}

/// Pattern: Abstract Factory – makes tile links of exactly the spec the chain kit asks for.
#[derive(Clone, Copy, Debug, Default)]
pub struct TileChainSubject;

#[async_trait(?Send)]
impl ChainSubject for TileChainSubject {
    type Source = TileLink;

    fn make(&self, spec: Spec) -> Arc<TileLink> {
        let source = Described {
            id: spec.id,
            terms: spec.terms,
            reach: spec.reach,
        };
        let record = record_in(&source, spec.status);
        Arc::new(TileLink::described(
            Arc::new(source),
            record,
            spec.kind,
            spec.scope,
        ))
    }

    /// A tile link never holds a login: the credential is a port of the kind's reader, which no link here has.
    fn vault_calls(&self) -> usize {
        0
    }
}

/// Runs the rows of the generic chain on tile links.
pub async fn check_tile_link_chain() -> Report {
    check_chain(&TileChainSubject).await
}

/// Runs `check_dimension` on the area and the zoom dimension of a tile record: each must cover what it should and say
/// no to a value of another type. The two reports, area first.
///
/// # Panics
/// Never: the fixture tile is inside the pyramid at level 3.
pub async fn check_tile_dimensions(area: Bounds, zooms: ZoomRange) -> (Report, Report) {
    let limits = TileLimits::default();
    let level = zooms.min();
    let tile = TileId::new(level, 0, 0).unwrap_or_else(|_| unreachable!("tile 0/0 exists"));
    let other = Zoom::new(0, &limits).unwrap_or_else(|_| unreachable!("level 0 exists"));
    // A value of the right dimension name but of the other dimension's type.
    let area_report = check_dimension(
        &AreaDimension::new(area),
        AskedArea::facet(tile),
        mislabelled(AreaDimension::name_of_dimension(), AskedZoom(other)),
    )
    .await;
    let zoom_report = check_dimension(
        &ZoomDimension::new(zooms),
        AskedZoom::facet(level),
        mislabelled(ZoomDimension::name_of_dimension(), AskedArea(tile)),
    )
    .await;
    (area_report, zoom_report)
}

/// A facet named like a dimension, holding the value of another.
fn mislabelled(
    name: fs_delivery::DimensionName,
    value: impl fs_delivery::FacetValue,
) -> fs_delivery::Facet {
    fs_delivery::Facet::new(name, Box::new(value))
}
