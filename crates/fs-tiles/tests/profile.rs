//! A chain profile orders the chain; the answer names the source that gave it.
//!
//! Pattern: Specification – each test is one public promise of the profile and of the chain's answer.

use std::sync::Arc;

use fs_delivery::{Permission, SourceId, Terms};
use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{Node, ProfileRef, ProfileSubject};
use fs_tiles::{
    ChainProfile, MapChainSubject, MemoryTiles, TileData, TileId, TileLimits, TileLink, Zoom,
};

fn id(name: &str) -> SourceId {
    SourceId::local(name).unwrap()
}

fn tile() -> TileId {
    TileId::new(Zoom::new(1, &TileLimits::default()).unwrap(), 0, 0).unwrap()
}

fn link(name: &str, tile_text: &str, with_tile: bool) -> TileLink {
    let mut source = MemoryTiles::new(
        id(name),
        Terms::new(
            Permission::Allowed,
            Permission::Forbidden,
            Permission::Forbidden,
        ),
    );
    if with_tile {
        let data = TileData::within(tile_text, &TileLimits::default()).unwrap();
        source.insert(tile(), data);
    }
    TileLink::host_supplied(Arc::new(source))
}

fn profile_node(name: &str, sources: &[&str]) -> Node {
    let mut node = Node::new("profile", name);
    node.values = sources.iter().map(|s| Value::new("source", s)).collect();
    node
}

#[tokio::test]
async fn the_profile_order_wins_over_the_order_of_the_links() {
    let profile = ChainProfile::read(&profile_node("two", &["b", "a", "gone"])).unwrap();
    let chain = profile.chain(vec![link("a", "A", true), link("b", "B", true)]);
    let answered = chain.answer(tile()).await.unwrap();
    assert_eq!(answered.value.as_bytes(), b"B");
    assert_eq!(answered.by, id("b"));
    assert!(!answered.fallback);
    assert_eq!(chain.ignored(), [id("gone")]);
}

#[tokio::test]
async fn the_answer_of_a_later_source_is_a_fallback_and_names_it() {
    let profile = ChainProfile::read(&profile_node("two", &["b", "a"])).unwrap();
    let chain = profile.chain(vec![link("a", "A", true), link("b", "", false)]);
    let answered = chain.answer(tile()).await.unwrap();
    assert_eq!((answered.by, answered.fallback), (id("a"), true));
}

#[tokio::test]
async fn nothing_serving_names_every_source() {
    let profile = ChainProfile::read(&profile_node("two", &["a", "b"])).unwrap();
    let chain = profile.chain(vec![link("a", "", false), link("b", "", false)]);
    let refusals = chain.answer(tile()).await.unwrap_err();
    assert_eq!(refusals.len(), 2);
}

#[test]
fn a_profile_with_a_source_twice_or_a_bad_name_is_refused() {
    assert!(ChainProfile::read(&profile_node("two", &["a", "a"])).is_err());
    assert!(ChainProfile::read(&profile_node("Bad Name", &["a"])).is_err());
    assert!(MapChainSubject.check(&profile_node("ok", &["a"])).is_ok());
    assert!(
        MapChainSubject
            .check(&profile_node("ok", &["a", "a"]))
            .is_err()
    );
    assert_eq!(
        ProfileRef::named("ok").unwrap(),
        *ChainProfile::read(&profile_node("ok", &[])).unwrap().name()
    );
}
