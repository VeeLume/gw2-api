//! `/v2/outfits` endpoint — outfits.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// An outfit.
#[gw2_endpoint(path = "outfits", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outfit {
    pub id: OutfitId,
    pub name: String,
    pub icon: String,
    /// Items that unlock the outfit.
    pub unlock_items: Vec<ItemId>,
}
