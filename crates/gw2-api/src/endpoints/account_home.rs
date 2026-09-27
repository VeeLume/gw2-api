//! `/v2/account/home/*` and `/v2/account/homestead/*` — home instance and homestead unlocks.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::account::AccountEndpoint;
use crate::endpoints::home::{HomeCatId, HomeNodeId};
use crate::endpoints::homestead::{DecorationId, GlyphId};

/// Handle for `/v2/account/home/*`. Access via `client.account().home()`.
#[gw2_endpoint(path = "account/home", namespace, auth)]
pub struct AccountHome;

/// Cats found for the home instance.
///
/// Returns plain ids even though schemas before 2019-03-22 are documented to return
/// `{ id, hint }` objects: the endpoint ignores the schema version
/// (<https://github.com/gw2-api/issues/issues/140>).
#[gw2_endpoint(path = "account/home/cats", auth, collection, item = HomeCatId)]
pub struct AccountHomeCats;

/// Unlocked home instance nodes.
#[gw2_endpoint(path = "account/home/nodes", auth, collection, item = HomeNodeId)]
pub struct AccountHomeNodes;

/// Handle for `/v2/account/homestead/*`. Access via `client.account().homestead()`.
#[gw2_endpoint(path = "account/homestead", namespace, auth)]
pub struct AccountHomestead;

/// A decoration placed in or stored for the homestead.
#[gw2_endpoint(path = "account/homestead/decorations", auth, collection)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountDecoration {
    pub id: DecorationId,
    pub count: u32,
}

/// Unlocked homestead glyphs.
#[gw2_endpoint(path = "account/homestead/glyphs", auth, collection, item = GlyphId)]
pub struct AccountGlyphs;
