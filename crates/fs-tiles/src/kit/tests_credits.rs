//! The credits row fails on a surface that hides, drops or invents a line.
//!
//! Pattern: Test Double (mutant) – one hostile surface per way of hiding.

use std::sync::{Arc, Mutex};

use fs_delivery::{Attribution, CreditSurface, Credits, SourceId, Terms};

use super::check_attribution_floor;
use crate::MemoryTiles;

/// Shows what it is told, changed by `how`.
struct Surface {
    how: fn(Vec<Attribution>) -> Vec<Attribution>,
    held: Mutex<Vec<Attribution>>,
}

impl CreditSurface for Surface {
    fn show(&self, credits: &Credits) {
        *self.held.lock().unwrap() = (self.how)(credits.lines().cloned().collect());
    }
    fn shown(&self) -> Credits {
        // The credits are made by `Credits::of` from sources only: a surface hands its lines back through sources.
        let sources: Vec<Arc<dyn crate::TileSource>> = self
            .held
            .lock()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(n, credit)| {
                let terms = Terms::default().with_attribution(credit.clone());
                Arc::new(MemoryTiles::new(
                    SourceId::local(&format!("s{n}")).unwrap(),
                    terms,
                )) as Arc<dyn crate::TileSource>
            })
            .collect();
        let refs: Vec<&dyn fs_delivery::Sourced> =
            sources.iter().map(|s| s.as_ref() as _).collect();
        Credits::of(&refs)
    }
}

fn used() -> Vec<Arc<dyn crate::TileSource>> {
    let make = |name: &str, credit: &str| -> Arc<dyn crate::TileSource> {
        let terms = Terms::default().with_attribution(Attribution::new(credit).unwrap());
        Arc::new(MemoryTiles::new(SourceId::local(name).unwrap(), terms))
    };
    let a = make("a", "© Alpha");
    vec![Arc::clone(&a), make("b", "© Beta"), a]
}

async fn credit_row(how: fn(Vec<Attribution>) -> Vec<Attribution>) -> Vec<String> {
    let surface = Surface {
        how,
        held: Mutex::new(Vec::new()),
    };
    super::tests::names(&check_attribution_floor(&surface, &used()).await, 1)
}

#[tokio::test]
async fn a_surface_that_hides_or_invents_a_credit_fails_the_credits_row() {
    assert_eq!(credit_row(|lines| lines).await, super::tests::no_failures());
    assert_eq!(
        credit_row(|lines| lines[..1].to_vec()).await,
        ["tile-credits.every-used-source-shown"]
    );
    assert_eq!(
        credit_row(|mut lines| {
            lines.push(Attribution::new("© Nobody asked").unwrap());
            lines
        })
        .await,
        ["tile-credits.every-used-source-shown"]
    );
    assert_eq!(
        credit_row(|_| Vec::new()).await,
        ["tile-credits.every-used-source-shown"]
    );
}
