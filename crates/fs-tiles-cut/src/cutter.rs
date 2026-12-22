//! The cutter: all features in, one tile at a time out.
//!
//! Pattern: Pipeline - features in, per tile: select, project, clip, encode; one tile at a time out so memory stays bounded.

use fs_kernel_types::coded::Coded;
use fs_tiles::{TileCode, TileData, TileId, TileLimits};
use geo::{Coord, MapCoords, Rect};
use mvt::{GeomEncoder, GeomType, Tile};

use crate::clip::{Clipped, clip};
use crate::project::to_tile;
use crate::source::SourceLayer;

/// Pattern: Value object – how a tile is cut. Both are facts of the format with a default, never a hidden constant of
/// the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutLimits {
    extent: u32,
    margin: u32,
}

impl CutLimits {
    /// The usual vector tile: extent 4096, a margin of 64 units so that lines and fills do not show seams.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            extent: 4096,
            margin: 64,
        }
    }
}

/// Pattern: Builder – the layers of one source; [`Cutter::tile`] cuts a tile on demand.
#[derive(Clone, Debug)]
pub struct Cutter {
    layers: Vec<SourceLayer>,
    cut: CutLimits,
}

impl Cutter {
    /// A cutter over `layers`.
    #[must_use]
    pub fn new(layers: Vec<SourceLayer>, cut: CutLimits) -> Self {
        Self { layers, cut }
    }

    /// The vector tile `id`, or `None` when no feature reaches it.
    ///
    /// # Errors
    /// `too-large`: the tile is bigger than `limits` allow. `invalid-tile`: the encoder refused a geometry.
    pub fn tile(
        &self,
        id: TileId,
        limits: &TileLimits,
    ) -> Result<Option<TileData>, Coded<TileCode>> {
        let extent = f64::from(self.cut.extent);
        let margin = f64::from(self.cut.margin);
        let window = Rect::new(
            Coord {
                x: -margin,
                y: -margin,
            },
            Coord {
                x: extent + margin,
                y: extent + margin,
            },
        );
        let (zoom, x, y) = (id.zoom().level(), id.x(), id.y());
        let mut tile = Tile::new(self.cut.extent);
        let mut any = false;
        for layer in &self.layers {
            let mut out = tile.create_layer(layer.name.as_str());
            let mut has = false;
            for feature in &layer.features {
                let local = feature
                    .geometry
                    .map_coords(|c| to_tile(c, zoom, x, y, extent));
                let mut pieces = Vec::new();
                clip(&local, &window, &mut pieces);
                for piece in pieces {
                    let data = encode(&piece)?;
                    let mut f = out.into_feature(data);
                    if let Some(name) = &feature.name {
                        f.add_tag_string("name", name);
                    }
                    out = f.into_layer();
                    has = true;
                }
            }
            if has {
                tile.add_layer(out)
                    .map_err(|_| Coded::new(TileCode::InvalidTile))?;
                any = true;
            }
        }
        if !any {
            return Ok(None);
        }
        let bytes = tile
            .to_bytes()
            .map_err(|_| Coded::new(TileCode::InvalidTile))?;
        TileData::within(bytes, limits).map(Some)
    }
}

fn bad<E>(_: E) -> Coded<TileCode> {
    Coded::new(TileCode::InvalidTile)
}

fn encode(piece: &Clipped) -> Result<mvt::GeomData, Coded<TileCode>> {
    match piece {
        Clipped::Points(all) => {
            let mut e = GeomEncoder::new(GeomType::Point);
            for c in all {
                e.add_point(c.x, c.y).map_err(bad)?;
            }
            e.encode().map_err(bad)
        }
        Clipped::Lines(all) => {
            let mut e = GeomEncoder::new(GeomType::Linestring);
            for line in &all.0 {
                for c in line.coords() {
                    e.add_point(c.x, c.y).map_err(bad)?;
                }
                e.complete_geom().map_err(bad)?;
            }
            e.encode().map_err(bad)
        }
        Clipped::Polygons(all) => {
            let mut e = GeomEncoder::new(GeomType::Polygon);
            for polygon in &all.0 {
                for ring in std::iter::once(polygon.exterior()).chain(polygon.interiors()) {
                    for c in ring.coords() {
                        e.add_point(c.x, c.y).map_err(bad)?;
                    }
                    e.complete_geom().map_err(bad)?;
                }
            }
            e.encode().map_err(bad)
        }
    }
}
