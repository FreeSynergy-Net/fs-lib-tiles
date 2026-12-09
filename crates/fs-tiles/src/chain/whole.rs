//! What a chain tells about itself, from what its links tell.
//!
//! Pattern: Composite – the whole promises no more than every part allows.

use std::sync::Arc;

use fs_delivery::{Attribution, LoginNeed, Permission, SourceId, Terms, Use};
use fs_kernel_decision::Ruling;

use crate::TileSource;

/// `chain[a,b]` of the shown ids. An address loses its `://`: a chain is a thing of this device.
///
/// # Panics
/// Never: the name starts with `chain[` and holds no `://`.
pub(super) fn id(links: &[Arc<dyn TileSource>]) -> SourceId {
    let names: Vec<String> = links.iter().map(|l| l.id().to_string()).collect();
    let name = format!("chain[{}]", names.join(",")).replace("://", " ");
    SourceId::local(&name).expect("a chain name is a local name")
}

/// A use is allowed when every link allows it; every credit is kept, the slowest rate wins. Never cache a chain as
/// a whole: its key is made of the shown ids, so a cache goes around the single link.
pub(super) fn terms(links: &[Arc<dyn TileSource>]) -> Terms {
    if links.is_empty() {
        return Terms::default();
    }
    let all = |wanted: Use| {
        let yes = links
            .iter()
            .all(|l| matches!(l.terms().allows(wanted), Ruling::Yes(())));
        if yes {
            Permission::Allowed
        } else {
            Permission::Forbidden
        }
    };
    let mut terms = Terms::new(Permission::Forbidden, all(Use::Offline), all(Use::Prefetch));
    let mut credits: Vec<String> = Vec::new();
    for credit in links.iter().filter_map(|l| l.terms().attribution()) {
        let credit = credit.to_string();
        if !credits.contains(&credit) {
            credits.push(credit);
        }
    }
    if let Ok(credit) = Attribution::new(&credits.join(", ")) {
        terms = terms.with_attribution(credit);
    }
    if let Some(rate) = links
        .iter()
        .filter_map(|l| l.terms().rate())
        .max_by_key(fs_delivery::Rate::pause)
    {
        terms = terms.with_rate(rate);
    }
    // The first link that asks for one. The chain sends no request of its own: each link keeps its own key.
    if let Some(login) = links
        .iter()
        .map(|l| l.terms().login())
        .find(|login| matches!(login, LoginNeed::Required(_)))
    {
        terms = terms.with_login(login.clone());
    }
    terms
}
