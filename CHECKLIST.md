# Checklist: fs-lib-tiles

What is left to complete this repo.

- [ ] rust-version 1.99 of this lib (`Cargo.toml`, `[workspace.package]`) is above the floor 1.95 (CI toolchain 1.99.1): needs a reason or a lower value.

## Repository handler RH-2 (branch `unreviewed/rh2-tiles`)

- [x] DEV dependency: `fs-delivery` (branch `unreviewed/rh1-chain-c`, head a4484865ba2667facdcaeb7a400f65dc7d565438) and `fs-kernel-license` are git sources on this branch only: replace by the registry pin when the delivery version is served; no landing on main with a git source. (2026-12-15, branch unreviewed/repin-071-c: fs-delivery and fs-kernel-license are registry pins; fs-geo 0.0.1 now a registry pin too)
- [ ] Readers behind `ReaderKind` have no bodies yet: `pmtiles-file` and `pmtiles-http` in `fs-tiles-pmtiles` (over `RangeRead`), `xyz`, `wmts`, `wms`, `vector-tiles` in a new member crate that owns the network code. A kind without a reader is refused by `Readers::open` (`source-unavailable`), never a panic.
- [ ] `TileSourceRecord`: TOML `import`/`export` over `SourceRecord::import`; the offline credit generic in `fs_delivery::SourceRecord` if a second kind needs it.
- [ ] `ChainProfile::read` reads local source ids only; an id that is an address needs `RemoteAddress` (card in fs-delivery: `SourceId` from its shown form). The shipped default profile (local providers, `world-base`, `osm-regional`, `osm-org-last-resort`) as data of the subject `map-chain` (SC-5).
- [x] Host-supplied links carry `SourceRecord::host_supplied` (no licence, no check) (2026-12-15). Still open: remove `TileChain::new` after one release.
- [x] `TileLink::new` refuses a source whose terms or reach differ from the record's: the record is the one truth; kit row `tile-link.record-is-the-truth` (2026-12-15).
- [ ] A reprojecting adapter for other coordinate systems than Web-Mercator (`Crs` has one value).
- [x] Credit of the ANSWERING link: `TileChain::answer` returns `Answered { by, fallback }` (2026-12-15).
- [ ] FULL review and mutation tests of fs-tiles-pmtiles, fs-tiles-cache and fs-tiles-region (remote fetch, cache, hostile PMTiles) before V1 (advisor b9, 15.12.).
