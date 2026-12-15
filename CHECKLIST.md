# Checklist: fs-lib-tiles

What is left to complete this repo.

- [ ] rust-version 1.99 of this lib (`Cargo.toml`, `[workspace.package]`) is above the floor 1.95 (CI toolchain 1.99.1): needs a reason or a lower value.

## Map sources catalog (SC-2 interfaces on `unreviewed/sc2-profile`; SC-3 bodies)

- [ ] SC-3 (level 2): bodies of `TileSourceRecord` (`answers_at`, TOML `import`/`export` over `SourceRecord::import`), `TileKind`/`KindName`, `MatrixSet`, `Readers` (register, `of`, `open`), `ChainProfile` (`new`, `read`, `applying`, `build`), `Applicability::contains`, `Scoped`, `ChainSubject::check`.
- [ ] SC-3: the kit rows of `check_tile_record` (five), `check_chain_profile` (four) and `check_attribution_floor` (one), each with a mutant that makes it fail.
- [ ] SC-3: readers behind `ReaderKind` for the six kinds: `pmtiles-file` and `pmtiles-http` in `fs-tiles-pmtiles` (over `RangeRead`), `xyz`, `wmts`, `wms`, `vector-tiles` in a new member crate that owns the network code (card: decide the crate with the cut of SC-5).
- [ ] The offline credit (`TileSourceRecord::with_offline_credit`, the dated BKG document) is generic: move it to `fs_delivery::SourceRecord` if weather or holiday sources need a second credit.
- [ ] A reprojecting adapter for other coordinate systems than Web-Mercator (`Crs` has one value; BKG also offers EPSG:25832, ignored in slice 1).
- [ ] The shipped default profile `default` (local providers, `world-base`, `osm-regional`, `osm-org-last-resort`) as data of the subject `map-chain` (SC-5).
- [ ] DEV dependency: `fs-delivery` is a git dependency on the head of `unreviewed/sc2-record` (the source record): replace by the registry pin when the delivery version with the record is served.
