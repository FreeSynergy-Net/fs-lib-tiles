# Changelog

## 0.0.1 (not released)

- `fs-tiles` (no I/O): `TileId`, `Zoom`, `ZoomRange`, `Coverage` (Hilbert order), `TileData`, `SourceInfo`,
  `DataVersion`, `TileSource`, `TileChain`, `NoTiles`, `MemoryTiles`, `TileLimits` (profile data under
  `fs.tiles.limit.*`, ceilings in code), `TileCode`, conformance kit (feature `conformance`). Moved from fs-maps.
- `fs-tiles-pmtiles`: `RangeRead` with `FileRange` and `HttpRange`, `PmtilesArchive`, `Reopening` with `OpenTiming`
  (`fs.tiles.open.*`), guard and bounded unpacking under `TileLimits`; `pmtiles` 0.28.1 without zstd; only the very
  first read counts as the header (M0). Kit (feature `conformance`): `check_range_read`, `hostile`. Test equipment
  (feature `testutil`). Moved from fs-maps.
- A `TileChain` claims no login of its own. `DataVersion` is the one of `fs-delivery`.
