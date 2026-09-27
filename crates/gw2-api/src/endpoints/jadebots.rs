//! `/v2/jadebots` endpoint — jade bot skins.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// A jade bot skin.
#[gw2_endpoint(path = "jadebots", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JadeBot {
    pub id: JadeBotId,
    pub name: String,
    /// May contain `<c=@…>` markup.
    pub description: String,
    /// The item that unlocks the skin.
    pub unlock_item: ItemId,
}
