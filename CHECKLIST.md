# Checklist: fs-lib-tiles

What is left to complete this repo.

- [ ] rust-version 1.99 of this lib (`Cargo.toml`, `[workspace.package]`) is above the floor 1.95 (CI toolchain 1.99.1): needs a reason or a lower value.

## Repository handler RH-2 (branch `unreviewed/rh2-tiles`)

- [ ] DEV dependency: `fs-delivery` (branch `unreviewed/rh1-chain-b`, head 118810844e01cffdccd517bd15d29f9761ad7bfb) and `fs-kernel-license` are git sources on this branch only: replace by the registry pin when the delivery version is served; no landing on main with a git source.
- [ ] Readers behind `ReaderKind` have no bodies yet: `pmtiles-file` and `pmtiles-http` in `fs-tiles-pmtiles` (over `RangeRead`), `xyz`, `wmts`, `wms`, `vector-tiles` in a new member crate that owns the network code. A kind without a reader is refused by `Readers::open` (`source-unavailable`), never a panic.
- [ ] `TileSourceRecord`: TOML `import`/`export` over `SourceRecord::import`; the offline credit generic in `fs_delivery::SourceRecord` if a second kind needs it.
- [ ] `ChainProfile::read` reads local source ids only; an id that is an address needs `RemoteAddress` (card in fs-delivery: `SourceId` from its shown form). The shipped default profile (local providers, `world-base`, `osm-regional`, `osm-org-last-resort`) as data of the subject `map-chain` (SC-5).
- [ ] Host-supplied links (`TileChain::new`, `TileLink::host_supplied`) carry a record with licence `CC0-1.0` only to be enabled: ask fs-delivery for a host-supplied flavour of the record, then remove `TileChain::new` after one release.
- [ ] `TileLink` takes terms and reach from the SOURCE, not from the record: decide in the reader (record is the catalog's claim, the source the truth) and kit a row.
- [ ] A reprojecting adapter for other coordinate systems than Web-Mercator (`Crs` has one value).
- [x] Credit of the ANSWERING link: `TileChain::answer` returns `Answered { by, fallback }` (2026-12-15).
