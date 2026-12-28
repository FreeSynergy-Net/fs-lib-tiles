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
- [ ] 21.12. Antimeridian boxes as two parts in coverage · the stock refuses boxes crossing the antimeridian; T0 decides with one test (decision needed)
- [ ] 21.12. Attribution floor as kit row · The viewer cannot hide the attribution a source's terms demand; make it a kit row
- [ ] 21.12. Attribution of the link that answered a tile · map should show the credit of the source that served the tile, not of all links
- [ ] 21.12. Bundling OSM-derived world base needs licence answer · Only Natural Earth may be shipped as world base until a licence check says an OSM-derived extract may be bundled (ODbL share-alike) (decision needed)
- [ ] 21.12. Cache size check on read and write from the active limit · no fixed 8 MiB in the cache crate; oversize files on disk are treated as missing
- [ ] 21.12. Card: ByteSize to move to fs-types; tests/conformance.rs 236 lines
- [ ] 21.12. Directory states the current version of each map · The signed directory names the current version; an old map stays usable, with an adjustable maximum age
- [ ] 21.12. Full review and mutation tests of pmtiles, cache and region crates before V1
- [ ] 21.12. Gate against keys in URL query · A key placement that puts a secret into the URL query is refused when the provider also offers a header, since logs keep URLs
- [ ] 21.12. Get the crate into the registry index · Tag v0.0.1 exists, but CI publish produced no index row for fs-tiles
- [ ] 21.12. Library declares Rust version 1.99 above the project floor · the floor moves from 1.89 to 1.95; lower the declaration or record which feature needs 1.99
- [ ] 21.12. Map source registry with licence and attribution · Map sources are objects in a registry: OSM (crowd), OGC (official, free) and OHM (historical); licence and attribution are required per source; access to a source with a login comes from the vault
- [ ] 21.12. Offline and prefetch use of the openstreetmap tile server is refused by data plus host floor · the two shipped forbidden rows stay as floor, profiles may only add hosts
- [ ] 21.12. Re-check gate for old checked dates · A checked date older than a limit (for example 12 months) turns an enabled source into re-check, then disabled by profile
- [ ] 21.12. Reader bodies behind ReaderKind · pmtiles-file, pmtiles-http, xyz, wmts, wms and vector-tiles readers still to write
- [ ] 21.12. Remote tile chain must not claim a login of its first link · chain copies the first link's login requirement, so the host asks the vault for the chain and shows a false login-missing; delete that block and add a kit row
- [ ] 21.12. Remove the token from stored addresses after the maps module lands · a legacy address with a token in its query still works but is redacted; refuse after M6
- [ ] 21.12. Reprojecting adapter
- [ ] 21.12. Stale cache answers only with offline permission · a cache may serve an expired copy only when the source terms also allow offline use; kit row with failing source
- [ ] 21.12. Tile limits and remote rules as data with code floors · defaults ship in the settings catalog, profiles may only be stricter than the floors; table of 15 values
- [ ] 21.12. Tiles as a resource with levels · Map tiles (PMTiles v3, Shortbread schema, OSM data with attribution, own copy) are loaded per city, then state, then country; a large map is the small maps together (like OsmAnd)
- [ ] 21.12. TOML import and export of TileSourceRecord
- [ ] 21.12. Two versions of the interfaces in one graph · The tile library pulls interfaces 0.6.3 and the decision crate 0.6.3, so a git-revision dependency from the map module would put two versions in one graph
- [ ] 21.12. Unverified facts before the build · byte size type location in shared types, the decision Ruling name, the pmtiles writer API, and the bounding box behaviour are not checked
- [ ] 21.12. Upstream directory-limit copy block in the pmtiles reader stays as a card · the copied directory size guard from the upstream pmtiles crate is kept until an upstream fix
- [ ] 21.12. Writer for region archives with rename on finish · builder writes a hidden temporary file, becomes visible only on finish, supports gzip, brotli and no compression, never zstd
- [x] (23.12.2026) Policy decisions and evidence of the deleted fs-maps DESIGN.md/RESEARCH.md extracted into DESIGN.md (advisor card K1; the full original stays in the fs-maps branch archive/2026-12-23/pre-data-only)
- [ ] 28.12.2026 MOVE TO THE CORE LINE (card of the maps module move, fs-module-map CHECKLIST H0; ruled 28.12.2026): the maps module and the component `fs-components-map` move to the core family (`fs-core-value` and friends, no `fs-kernel-*` in new parts). This lib is a consumer of the kernel line: its Zoom, TileCount, ByteSize and SourceName and the cache crate (today fs-kernel-types 0.2.5, fs-kernel-interfaces 0.8.6, fs-kernel-decision 0.8.6). The place of the move is the Place of `fs-object-place` (its own small object: the `geo:` URI, RFC 5870; user correction 28.12.2026, not a value of `fs-core-value`); paging is the paging of the host's list read in `fs-core-object` (no domain object); `Zoom`, `Bounds`, `TileCount` and `SourceName` are built on the core `Place` and live in the map module's crate or a small core-family lib (decided in the map card H2), so this lib's types of that kind go there or are rebuilt on the core values in the same wave; no re-export of the old path, no adapter. Consumers to move in the same wave: fs-module-map, fs-components-map. Waits for the repository `fs-object-place`.
- [ ] 28.12. From the triage of the legacy program fs-maps (two rows not carried; carried at the home of the core move card of this repo, never as new code in this library: libraries are the old line, user rule 27.12.): (1) region: a zoom outside the source's range is clamped to the source and the missing tiles are counted (old row `zoom_clamped_to_source_and_missing_counted`); (2) source chain: a chain asks nobody about a tile that cannot exist (old row `a_chain_asks_nobody_about_a_tile_that_cannot_exist`).

