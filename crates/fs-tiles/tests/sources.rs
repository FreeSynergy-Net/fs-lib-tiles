//! The sources: the fallback and provider tests of fs-maps on the new interface, and the limits.
//!
//! Pattern: Strategy – every source is used through the one trait.

#![allow(
    deprecated,
    reason = "the tests of the chain keep the old constructor for one release"
)]

use std::sync::Arc;

use fs_delivery::{LoginNeed, Permission, SecretPlacement, SourceId, Sourced, Terms, Use};
use fs_kernel_decision::Ruling;
use fs_tiles::{
    MemoryTiles, NoTiles, TileChain, TileCode, TileData, TileId, TileLimitValues, TileLimits,
    TileSource, Zoom,
};

fn id(x: u32, y: u32) -> TileId {
    TileId::new(Zoom::new(1, &TileLimits::default()).unwrap(), x, y).unwrap()
}

fn data(text: &str) -> TileData {
    TileData::within(text.as_bytes(), &TileLimits::default()).unwrap()
}

fn memory(name: &str, terms: Terms) -> MemoryTiles {
    MemoryTiles::new(SourceId::local(name).unwrap(), terms)
}

#[tokio::test]
async fn fallback_order() {
    let mut a = memory("a", Terms::default());
    a.insert(id(0, 0), data("A"));
    let mut b = memory("b", Terms::default());
    b.insert(id(0, 0), data("B"));
    b.insert(id(1, 1), data("B2"));
    let chain = TileChain::new(vec![Arc::new(a), Arc::new(b)]);
    assert_eq!(chain.tile(id(0, 0)).await.unwrap(), Some(data("A")));
    assert_eq!(chain.tile(id(1, 1)).await.unwrap(), Some(data("B2")));
    assert_eq!(chain.tile(id(0, 1)).await.unwrap(), None);
    assert_eq!(chain.id().to_string(), "chain[a,b]");
}

#[test]
fn a_chain_allows_only_what_every_link_allows_and_is_never_cached_whole() {
    let open = Terms::new(
        Permission::Allowed,
        Permission::Allowed,
        Permission::Allowed,
    );
    let part = Terms::new(
        Permission::Allowed,
        Permission::Allowed,
        Permission::Forbidden,
    );
    let chain = TileChain::new(vec![
        Arc::new(memory("a", open)),
        Arc::new(memory("b", part)),
    ]);
    assert_eq!(chain.terms().allows(Use::Offline), Ruling::Yes(()));
    for refused in [Use::Prefetch, Use::Cache] {
        assert!(matches!(chain.terms().allows(refused), Ruling::No(_)));
    }
}

#[tokio::test]
async fn a_chain_never_claims_the_login_of_a_link() {
    let terms = Terms::default().with_login(LoginNeed::Required(SecretPlacement::Bearer));
    let mut locked = memory("locked", terms);
    locked.insert(id(0, 0), data("L"));
    let chain = TileChain::new(vec![Arc::new(locked)]);
    assert_eq!(*chain.terms().login(), LoginNeed::Anonymous);
    assert_eq!(chain.tile(id(0, 0)).await.unwrap(), Some(data("L")));
}

#[tokio::test]
async fn sources_report_tile_read() {
    let mem = memory("mem", Terms::default());
    assert!(mem.capabilities().is_supported("tile.read"));
    assert_eq!(mem.capabilities().provider(), "tiles:mem");
    let failure = NoTiles.tile(id(0, 0)).await.unwrap_err();
    assert_eq!(failure.code(), TileCode::SourceUnavailable);
    let empty = TileChain::new(vec![Arc::new(NoTiles)]);
    for caps in [NoTiles.capabilities(), empty.capabilities()] {
        let why = caps.why_not("tile.read").unwrap();
        assert!(
            why.reason().contains("source-unavailable"),
            "{}",
            why.reason()
        );
    }
}

#[test]
fn the_shipped_catalog_is_read_by_the_settings_reader_and_gives_the_default() {
    let text = include_str!("../catalog/settings.toml");
    fs_settings::CatalogFile::parse(text, "fs-tiles").unwrap();
    assert_eq!(
        TileLimits::default(),
        TileLimits::within_ceilings(shipped()).unwrap()
    );
}

fn shipped() -> TileLimitValues {
    TileLimitValues {
        tile_bytes: 8 << 20,
        directory_bytes: 4 << 20,
        directory_budget: 64 << 20,
        in_flight: 4,
        max_zoom: 22,
    }
}

#[test]
fn nothing_goes_past_a_ceiling_and_no_tile_past_its_limit() {
    let past: [fn(&mut TileLimitValues); 6] = [
        |v| v.tile_bytes = (32 << 20) + 1,
        |v| v.directory_bytes = (4 << 20) + 1,
        |v| v.directory_budget = (256 << 20) + 1,
        |v| v.in_flight = 17,
        |v| v.in_flight = 0,
        |v| v.max_zoom = 32,
    ];
    for change in past {
        let mut values = shipped();
        change(&mut values);
        let error = TileLimits::within_ceilings(values).unwrap_err();
        assert_eq!(error.code(), TileCode::Policy);
    }
    let limits = TileLimits::default();
    assert!(TileData::within(vec![0; 8 << 20], &limits).is_ok());
    let big = TileData::within(vec![0; (8 << 20) + 1], &limits);
    assert_eq!(big.unwrap_err().code(), TileCode::TooLarge);
}
