//! The usage policy against a remote archive on the loopback, and what is shown of its URL.
//!
//! Pattern: Test Double (fake server) – it records what arrived.

mod common;

use std::sync::atomic::Ordering;

use common::*;
use fs_delivery::{
    HttpReach, LoginNeed, RemoteAddress, RemoteRules, SecretPlacement, Sourced, Terms, UserAgent,
};
use fs_tiles::{TileCode, TileLimits, TileSource};
use fs_tiles_pmtiles::testutil::payload;
use fs_tiles_pmtiles::{HttpRange, PmtilesArchive};

async fn open(url: &str) -> Result<impl TileSource + use<>, TileCode> {
    PmtilesArchive::open(remote(url), &TileLimits::default())
        .await
        .map_err(|e| e.code())
}

#[tokio::test]
async fn a_redirect_stays_on_its_host() {
    let dir = tempfile::tempdir().unwrap();
    let start = served(dir.path(), "A").await;
    let other = served(dir.path(), "B").await;
    // The same machine under another name is another host for the policy; another port is another service.
    let elsewhere = other.url.replace("map.pmtiles", "elsewhere.pmtiles");
    for target in [
        elsewhere.replace("127.0.0.1", "localhost"),
        elsewhere,
        "https://tile.openstreetmap.org/x.pmtiles".to_owned(),
    ] {
        start.redirect_to(&target);
        assert_eq!(open(&start.url).await.err(), Some(TileCode::Policy));
    }
    assert_eq!(other.requests.load(Ordering::SeqCst), 0, "it left");

    start.redirect_to(&start.url.replace("map.pmtiles", "moved.pmtiles"));
    let source = open(&format!("{}?token=secret", start.url)).await.unwrap();
    assert!(
        start.referers.lock().unwrap().is_empty(),
        "a Referer went out"
    );
    let tile = source.tile(id(1, 0, 0)).await.unwrap().unwrap();
    assert_eq!(tile.as_bytes(), payload("A", 1, 0, 0));
    assert!(start.user_agents.lock().unwrap().iter().all(|u| u == UA));
}

#[tokio::test]
async fn a_token_in_the_url_is_not_shown() {
    let dir = tempfile::tempdir().unwrap();
    let server = served(dir.path(), "S").await;
    let source = lazy(&format!("{}?token=secret", server.url));
    assert_eq!(source.id().to_string(), server.url);
    assert_eq!(
        source.capabilities().provider(),
        format!("tiles:{}", server.url)
    );
    assert!(source.tile(id(1, 0, 0)).await.unwrap().is_some());

    let dead = lazy("http://127.0.0.1:9/map.pmtiles?token=secret");
    for _ in 0..2 {
        let text = format!("{:?}", dead.tile(id(0, 0, 0)).await.unwrap_err());
        assert!(
            !text.contains("secret") && !text.contains("token"),
            "{text}"
        );
    }
}

#[tokio::test]
async fn a_source_that_needs_a_login_asks_nothing_without_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = served(dir.path(), "L").await;
    let rules = RemoteRules::default();
    let reach = HttpReach::new(&rules, &UserAgent::parse(UA, &rules).unwrap()).unwrap();
    let address = RemoteAddress::parse(&server.url, &rules).unwrap();
    let terms = Terms::default().with_login(LoginNeed::Required(SecretPlacement::Bearer));
    let read = HttpRange::new(address, &reach, terms, None);
    let e = PmtilesArchive::open(read, &TileLimits::default())
        .await
        .err()
        .unwrap();
    assert_eq!(e.code(), TileCode::Policy);
    assert_eq!(server.requests.load(Ordering::SeqCst), 0);
}
