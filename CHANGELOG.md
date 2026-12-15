# Changelog

## 0.0.1 (not released)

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
- Tile source record and chain profile, interfaces only (SC-2, bodies `todo!()` until SC-3): `TileSourceRecord` (extends
  `fs_delivery::SourceRecord`), `TileKind` with the `ReaderKind` objects and the `Readers` registry, `TileMatrix`,
  `ChainProfile` (subject `map-chain`), `Applicability`, `Scoped`, `OpenedSources`; kit `check_tile_record`,
  `check_chain_profile`, `check_attribution_floor`.
