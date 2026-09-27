//! `/v2/legendaryarmory` endpoint — items that can be stored in the legendary armory.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// A legendary item the armory can hold, keyed by its item id.
#[gw2_endpoint(path = "legendaryarmory", id_type = ItemId, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegendaryArmoryItem {
    pub id: ItemId,
    /// How many copies the armory can hold (e.g. 2 for rings and one-handed weapons).
    pub max_count: u32,
}
