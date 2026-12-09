# fs-tiles-region

One responsibility: an area and zoom range of one `TileSource` becomes one local PMTiles package, after the source's
terms allowed loading ahead and offline use. Not here: installing the package, cutting packages for a repository.

## versatiles: no (C dependencies)

`versatiles_container` 5.17.0 can cut a bbox into a new archive, but binds C zstd and a bundled C SQLite without a way
to switch them off. FreeSynergy stays pure Rust, so this crate writes with the `pmtiles` writer. The versatiles
command line may be used as an outside tool in CI to cut region packages. Re-check when zstd and mbtiles are optional
upstream.
