//! A remote archive, read with range requests.
//!
//! Pattern: Adapter – `HttpReach::range` of the shared base behind [`RangeRead`]. Usage policy, redirects, limits of
//! the body and the place of a secret are all decided there.

use std::sync::Arc;

use async_trait::async_trait;
use fs_delivery::{
    ByteRange, Credential, DeliveryCode, HttpReach, RangeAnswer, Reach, RemoteAddress, Secret,
    SourceId, Sourced, Terms,
};
use fs_kernel_types::coded::{Coded, ErrorCode};
use fs_tiles::TileCode;

use crate::RangeRead;

/// Pattern: Null Object – no vault: a source that needs a login is told `login-missing`.
struct NoCredential;

impl Credential for NoCredential {
    fn attach(&self, _to: &SourceId) -> Option<Secret> {
        None
    }
}

/// Pattern: Adapter – byte ranges of one address. The secret is asked for at every request and never kept.
#[derive(Clone)]
pub struct HttpRange {
    address: RemoteAddress,
    id: SourceId,
    reach: HttpReach,
    terms: Terms,
    credential: Arc<dyn Credential>,
}

impl HttpRange {
    /// The archive at `address`; nothing is sent yet.
    #[must_use]
    pub fn new(
        address: RemoteAddress,
        reach: &HttpReach,
        terms: Terms,
        credential: Option<Arc<dyn Credential>>,
    ) -> Self {
        Self {
            id: address.id(),
            address,
            reach: reach.clone(),
            terms,
            credential: credential.unwrap_or_else(|| Arc::new(NoCredential)),
        }
    }
}

/// The failure of the base as a tile failure; its code stays as the `cause`.
fn failure(error: &Coded<DeliveryCode>) -> Coded<TileCode> {
    let code = match error.code() {
        DeliveryCode::SourceModified => TileCode::SourceModified,
        DeliveryCode::TooManyBytes => TileCode::TooLarge,
        DeliveryCode::Http | DeliveryCode::RangeUnsupported => TileCode::SourceUnavailable,
        // Everything else the base refuses is a rule that forbids it.
        _ => TileCode::Policy,
    };
    Coded::new(code).with_text("cause", error.code().as_str())
}

impl Sourced for HttpRange {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    /// The farthest a request to a server goes; whether it is our own server this adapter cannot know.
    fn reach(&self) -> Reach {
        Reach::Provider
    }
}

#[async_trait]
impl RangeRead for HttpRange {
    async fn read(&self, range: ByteRange) -> Result<RangeAnswer, Coded<TileCode>> {
        let key = self
            .terms
            .key_for(&self.id, self.credential.as_ref())
            .map_err(|e| failure(&e))?;
        self.reach
            .range(&self.address, range, key.as_ref(), None)
            .await
            .map_err(|e| failure(&e))
    }
}
