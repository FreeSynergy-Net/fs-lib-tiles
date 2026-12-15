//! The record of one tile source.
//!
//! Pattern: Value object + Prototype – extends [`fs_delivery::SourceRecord`] (§7a.3): the generic part is HELD and
//! delegated, only the tile part is new (kind, area and zoom, matrix). It is `Sourced` and `Recorded`, so the one
//! record check of the delivery kit runs on it unchanged.

use fs_delivery::{
    Attribution, Reach, Recorded, RemoteRules, SourceId, SourceRecord, Sourced, Terms,
};
use fs_kernel_types::coded::Coded;

use crate::{Coverage, TileCode, TileId, TileKind, TileLimits, TileMatrix, ZoomRange};

/// Pattern: Value object + Prototype – a catalog entry of one tile source: the generic record plus the tile part.
/// No field is a secret: the credential is the name of a vault slot (in the generic record).
#[derive(Clone, Debug)]
pub struct TileSourceRecord {
    base: SourceRecord,
    kind: TileKind,
    area: Coverage,
    matrix: TileMatrix,
    offline_credit: Option<Attribution>,
}

impl TileSourceRecord {
    /// A tile record: the generic `base`, its `kind`, where it answers (`area`: box and zoom range, the whole world
    /// for a world base) and how its tiles lie.
    #[must_use]
    pub fn new(base: SourceRecord, kind: TileKind, area: Coverage, matrix: TileMatrix) -> Self {
        Self {
            base,
            kind,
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

    /// The kind of source.
    #[must_use]
    pub fn kind(&self) -> TileKind {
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
        let _ = id;
        todo!("SC-3")
    }

    /// Reads a tile record written as TOML (import): the generic part by `SourceRecord::import`, then the tile part.
    ///
    /// # Errors
    /// `policy`: an unknown kind, a zoom past the limits, a coordinate system other than Web-Mercator, an area that is
    /// no box; the refusals of the generic import (they come as `policy`
    /// with the delivery code in the parameters).
    pub fn import(
        wire: &str,
        rules: &RemoteRules,
        limits: &TileLimits,
    ) -> Result<Self, Coded<TileCode>> {
        let _ = (wire, rules, limits);
        todo!("SC-3")
    }

    /// The record as TOML (export).
    #[must_use]
    pub fn export(&self) -> String {
        todo!("SC-3")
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
}
