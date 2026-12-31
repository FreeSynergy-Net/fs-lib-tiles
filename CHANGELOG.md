# Changelog

## Unreleased

- Changed (R5 registry-switch; AI-assisted by Claude Sonnet 5.5): the address of our crate repository is the sparse index of the Repository: `.cargo/config.toml` and the `source` lines of `Cargo.lock`, nothing else (the named shape of `fs-ci pin-deps --registry`); no pin, no code change.

## 0.0.2 - 23.12.2026

- Changed: the kernel family is the 0.8 one (types 0.2.1, interfaces 0.8.0, decision 0.8.1, license 0.8.0, settings 0.13.0; pin only), `fs-geo` and `fs-delivery` 0.0.2.
- Changed: `fs-geo` is used without its `compute` feature (only `Bounds`, `Latitude`, `Longitude`), so the trait crate `fs-tiles` pulls no `geo` and no `rstar`.
- Added: crate `fs-tiles-cut` (cuts geo features into vector tiles; first slice for the world base).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- RH-2 b (branch `unreviewed/rh2-tiles-b`, delivery `unreviewed/rh1-chain-c`): a host-supplied link
  (`TileChain::new`, `TileLink::host_supplied`) is made with `SourceRecord::host_supplied`: no licence (`NotStated`),
  no check, never shown as verified; the invented `CC0-1.0`, the check date and the research page are gone.
  `TileLink::new` returns a `Result` and refuses a source whose terms or reach differ from its record's (the record is
  the one truth). Kit: `check_tile_link` (`tile-link.record-is-the-truth`, `tile-link.host-supplied-claims-nothing`).
- RH-2 (branch `unreviewed/rh2-tiles`, delivery on a git source): `TileChain` is an adapter over
  `fs_delivery::SourceChain` (scope, terms, reach and status questions before any ask; `TileChain::answer` names the
  answering source and says whether it was a fallback). `TileChain::new` is deprecated for one release (links are
  host-supplied: they cover everything); `TileChain::of_links` takes `TileLink`s and a `ChainOrder`. New: `TileSourceRecord`
  (kind `tile`, scope of the dimensions `area` and `zoom`), `TileLink`, `AreaDimension`, `ZoomDimension`, `tile_want`,
  `TileKind`/`KindName`, `ReaderKind`/`Readers`/`OpenEnv`, `MatrixSet`/`TileMatrix`/`Crs`, `ChainProfile` and the
  profile subject `MapChainSubject` (`map-chain`). Kit: `check_tile_record` (5 rows), `check_attribution_floor`,
  `check_tile_link_chain` (the generic chain rows on tile links), `check_tile_dimensions`.
- `fs-tiles` (no I/O): `TileId`, `Zoom`, `ZoomRange`, `Coverage` (Hilbert order), `TileData`, `SourceInfo`,
  `DataVersion`, `TileSource`, `TileChain`, `NoTiles`, `MemoryTiles`, `TileLimits` (profile data under
  `fs.tiles.limit.*`, ceilings in code), `TileCode`, conformance kit (feature `conformance`). Moved from fs-maps.
- `fs-tiles-pmtiles`: `RangeRead` with `FileRange` and `HttpRange`, `PmtilesArchive`, `Reopening` with `OpenTiming`
  (`fs.tiles.open.*`), guard and bounded unpacking under `TileLimits`; `pmtiles` 0.28.1 without zstd; only the very
  first read counts as the header (M0). Kit (feature `conformance`): `check_range_read`, `hostile`. Test equipment
  (feature `testutil`). Moved from fs-maps.
- `fs-tiles-cache`: the Decorator `Cached` around any `TileSource` and its `TileStore` (`CachePlace`, `CacheLimits`
  under `fs.tiles.cache.*`, `CacheStats`); a source whose terms forbid caching is neither read from nor written to
  disk, and the keep time a source asks is honoured. Directories are named by SHA-256 of source and version, `clear`
  removes only what the cache made. Kit (feature `conformance`): `check_decorator`. Moved from fs-maps.
- `fs-tiles-cache`: a copy answers for a source that failed or is past its time only where its terms allow offline use
  too; a cache folder that is a link, someone else's or open to group or others is refused (`cache-place`);
  `TileStore::open` takes the active `TileLimits`, and a file over its tile limit is removed unread.
- `fs-tiles-pmtiles`: `PmtilesWriter` (`ArchiveAbout`, `TileCompression`, `ArchiveReport`). `fs-tiles`: `RegionName`,
  `Coverage::contains`, codes `out-of-order`, `outside-coverage`, `empty`.
- `fs-tiles-region`: `RegionDownload` for a `RegionOrder` under `RegionLimits` (`fs.tiles.region.tiles`), refused when
  the terms of the source forbid loading ahead or offline use; `ProgressObserver`/`Carry`. Moved from fs-maps.
- A `TileChain` claims no login of its own. `DataVersion` is the one of `fs-delivery`.
- `fs-tiles`: `SourceName`, the checked name of a source in the host's source list (lower kebab, 1 to 48); not `fs_delivery::SourceId`.
