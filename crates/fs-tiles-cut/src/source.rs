//! What goes into the cutter.
//!
//! Pattern: Adapter - the port the cutter reads features from; a data format package implements it, the cutter knows no format.

use fs_kernel_types::coded::Coded;
use fs_tiles::TileCode;

/// Pattern: Value object – the name of a layer inside a tile (`land`, `countries`): lowercase letters, digits, `_`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LayerName(String);

impl LayerName {
    /// Checks the name once.
    ///
    /// # Errors
    /// `invalid-tile`: empty, longer than 64, or a character outside `a-z0-9_`.
    pub fn new(name: &str) -> Result<Self, Coded<TileCode>> {
        let ok = !name.is_empty()
            && name.len() <= 64
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if ok {
            Ok(Self(name.to_owned()))
        } else {
            Err(Coded::new(TileCode::InvalidTile))
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// One feature: a geometry in longitude and latitude (degrees) and its name, if it has one.
#[derive(Clone, Debug)]
pub struct SourceFeature {
    pub(crate) geometry: geo::Geometry<f64>,
    pub(crate) name: Option<String>,
}

impl SourceFeature {
    /// A feature of a point, line or polygon kind.
    #[must_use]
    pub fn new(geometry: geo::Geometry<f64>, name: Option<String>) -> Self {
        Self { geometry, name }
    }
}

/// The features of one layer.
#[derive(Clone, Debug)]
pub struct SourceLayer {
    pub(crate) name: LayerName,
    pub(crate) features: Vec<SourceFeature>,
}

impl SourceLayer {
    /// A layer with its features.
    #[must_use]
    pub fn new(name: LayerName, features: Vec<SourceFeature>) -> Self {
        Self { name, features }
    }
}
