//! The record of one tile source.
//!
//! Pattern: Value object + Prototype – extends [`fs_delivery::SourceRecord`] (§7a.3): the generic part is HELD and
//! delegated, only the tile part is new (kind, area and zoom, matrix). It is `Sourced` and `Recorded` (kind `tile`,
//! scope of two dimensions), so the one record check of the delivery kit runs on it unchanged.

use fs_delivery::{
    Attribution, Reach, Recorded, Scope, SourceId, SourceKindName, SourceRecord, Sourced, Terms,
};

use super::{TileKind, TileMatrix};
use crate::scope::{AreaDimension, ZoomDimension};
use crate::{Coverage, TileId, ZoomRange};

/// Pattern: Value object + Prototype – a catalog entry of one tile source: the generic record plus the tile part.
/// No field is a secret: the credential is the name of a vault slot (in the generic record).
#[derive(Debug)]
pub struct TileSourceRecord {
    base: SourceRecord,
    kind: TileKind,
    area: Coverage,
    matrix: TileMatrix,
    offline_credit: Option<Attribution>,
    scope: Scope,
}

impl TileSourceRecord {
    /// A tile record: the generic `base`, its `kind`, where it answers (`area`: box and zoom range, the whole world
    /// for a world base) and how its tiles lie.
    #[must_use]
    pub fn new(base: SourceRecord, kind: TileKind, area: Coverage, matrix: TileMatrix) -> Self {
        Self {
            base,
            kind,
            scope: scope_of(&area),
            area,
            matrix,
            offline_credit: None,
        }
    }

    /// The same record with the second credit a source asks for OFFLINE use (a dated data-sources document). The
    /// credit of use online stays in the terms of the generic record.
    #[must_use]
    pub fn with_offline_credit(mut self, credit: Attribution) -> Self {
        self.offline_credit = Some(credit);
        self
    }

    /// The generic part, to enable, disable, age or check it.
    #[must_use]
    pub fn base(&self) -> &SourceRecord {
        &self.base
    }

    /// The generic part, to tell it to change status.
    pub fn base_mut(&mut self) -> &mut SourceRecord {
        &mut self.base
    }

    /// The way this source is read (xyz, wmts, pmtiles-file ...); not the kind of the record (`tile`).
    #[must_use]
    pub fn reader_kind(&self) -> TileKind {
        self.kind
    }

    /// Where the source answers: box and zoom range.
    #[must_use]
    pub fn area(&self) -> Coverage {
        self.area
    }

    /// The zoom range of the source.
    #[must_use]
    pub fn zooms(&self) -> ZoomRange {
        self.area.zooms()
    }

    /// How its tiles lie.
    #[must_use]
    pub fn matrix(&self) -> &TileMatrix {
        &self.matrix
    }

    /// The credit for offline use, if the source asks a second one.
    #[must_use]
    pub fn offline_credit(&self) -> Option<&Attribution> {
        self.offline_credit.as_ref()
    }

    /// Tell the record a tile is wanted: whether this source answers there at all (area and zoom). A tile outside is
    /// not asked of the source and is no failure of it.
    #[must_use]
    pub fn answers_at(&self, id: TileId) -> bool {
        self.area.contains(id)
    }
}

/// The two dimensions of the scope of a tile source, from its area.
pub(super) fn scope_of(area: &Coverage) -> Scope {
    Scope::everything()
        .with(Box::new(AreaDimension::new(area.bounds())))
        .with(Box::new(ZoomDimension::new(area.zooms())))
}

impl Clone for TileSourceRecord {
    fn clone(&self) -> Self {
        Self {
            base: self.base.clone(),
            kind: self.kind,
            area: self.area,
            matrix: self.matrix.clone(),
            offline_credit: self.offline_credit.clone(),
            scope: scope_of(&self.area),
        }
    }
}

impl Sourced for TileSourceRecord {
    fn id(&self) -> &SourceId {
        self.base.id()
    }

    fn terms(&self) -> &Terms {
        self.base.terms()
    }

    fn reach(&self) -> Reach {
        self.base.reach()
    }
}

impl Recorded for TileSourceRecord {
    fn record(&self) -> &SourceRecord {
        &self.base
    }

    fn kind(&self) -> SourceKindName {
        SourceKindName::parse("tile").unwrap_or_else(|_| unreachable!("`tile` is a checked word"))
    }

    fn scope(&self) -> &Scope {
        &self.scope
    }
}

#[cfg(all(test, feature = "conformance"))]
impl TileSourceRecord {
    /// A record whose scope says something else than its area: the hostile of the kit's scope row.
    pub(crate) fn with_scope(mut self, scope: Scope) -> Self {
        self.scope = scope;
        self
    }
}
