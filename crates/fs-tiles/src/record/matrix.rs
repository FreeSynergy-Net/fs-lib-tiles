//! The coordinate system and the tile matrix of a source.
//!
//! Pattern: Value object – what a source says about how its tiles lie; slice 1 reads Web-Mercator only, another
//! system needs a reprojecting adapter (a card), and a record that names one is refused, not guessed.

use fs_kernel_types::coded::Coded;

use crate::TileCode;

/// The longest name of a matrix set.
const LONGEST: usize = 64;

/// The coordinate systems we read. A closed set of one for now; a new one comes with its adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Crs {
    /// EPSG:3857, the tiles of every web map.
    WebMercator,
}

/// Pattern: Value object – the name a WMTS service gives its tile matrix set (`WEBMERCATOR`, `GoogleMapsCompatible`):
/// 1 to 64 printable ASCII characters, no path separator.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MatrixSet(String);

impl MatrixSet {
    /// The matrix set `text`.
    ///
    /// # Errors
    /// `policy`: empty, too long, or with a character a name must not have.
    pub fn parse(text: &str) -> Result<Self, Coded<TileCode>> {
        let printable = |c: char| c.is_ascii_graphic() && c != '/' && c != '\\';
        if text.is_empty() || text.len() > LONGEST || !text.chars().all(printable) {
            return Err(Coded::new(TileCode::Policy).with_text("limit", "matrix-set"));
        }
        Ok(Self(text.to_owned()))
    }

    /// The name, as the service writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value object – how a source's tiles lie: the system and, for a WMTS, the matrix set to ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileMatrix {
    crs: Crs,
    set: Option<MatrixSet>,
}

impl TileMatrix {
    /// Web-Mercator, with the matrix set a WMTS wants (none for the other kinds).
    #[must_use]
    pub fn web_mercator(set: Option<MatrixSet>) -> Self {
        Self {
            crs: Crs::WebMercator,
            set,
        }
    }

    /// The coordinate system.
    #[must_use]
    pub fn crs(&self) -> Crs {
        self.crs
    }

    /// The matrix set to ask for, if the source has one.
    #[must_use]
    pub fn set(&self) -> Option<&MatrixSet> {
        self.set.as_ref()
    }
}
