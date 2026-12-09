//! Reads one tile of a remote archive on the loopback: `cargo run --example fetch_tiles --features testutil`.
//!
//! Pattern: Facade (usage) – reach, range, archive.

use fs_delivery::{HttpReach, RemoteAddress, RemoteRules, Terms, UserAgent};
use fs_tiles::{TileId, TileLimits, TileSource, Zoom};
use fs_tiles_pmtiles::testutil::{RangeServer, write_fixture};
use fs_tiles_pmtiles::{HttpRange, OpenTiming, Reopening};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("fixture.pmtiles");
    write_fixture(&file, 3)?;
    let server = RangeServer::start(&file).await?;

    let rules = RemoteRules::default();
    let agent = UserAgent::parse("FreeSynergy-tiles-example/0.0.1", &rules).map_err(code)?;
    let reach = HttpReach::new(&rules, &agent).map_err(code)?;
    let address = RemoteAddress::parse(&server.url, &rules).map_err(code)?;
    let read = HttpRange::new(address, &reach, Terms::default(), None);
    let limits = TileLimits::default();
    let source = Reopening::new(read, limits, OpenTiming::default());

    let zoom = Zoom::new(3, &limits).map_err(code)?;
    let tile = TileId::new(zoom, 4, 2).map_err(code)?;
    let size = source
        .tile(tile)
        .await
        .map_err(code)?
        .map(|t| t.size().bytes());
    println!("3/4/2: {size:?} bytes");
    Ok(())
}

fn code(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}
