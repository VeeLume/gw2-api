//! `/v2/homestead/*` endpoints — homestead decorations and glyphs (Janthir Wilds).

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// Handle for `/v2/homestead/*`. Access via `client.homestead()`.
#[gw2_endpoint(path = "homestead", namespace)]
pub struct Homestead;

/// A homestead decoration.
#[gw2_endpoint(path = "homestead/decorations", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decoration {
    pub id: DecorationId,
    pub name: String,
    pub description: String,
    pub icon: String,
    /// How many can be stored.
    pub max_count: u32,
    pub categories: Vec<DecorationCategoryId>,
}

/// A decoration category (e.g. "Architecture").
#[gw2_endpoint(path = "homestead/decorations/categories", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecorationCategory {
    pub id: DecorationCategoryId,
    pub name: String,
}

/// A gathering glyph for the homestead's nodes.
#[gw2_endpoint(path = "homestead/glyphs", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Glyph {
    /// E.g. `"alchemy_harvesting"`.
    pub id: GlyphId,
    /// The glyph item.
    pub item_id: ItemId,
    pub slot: GlyphSlot,
}

/// The gathering tool a glyph goes into.
#[gw2_enum(lowercase)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GlyphSlot {
    Harvesting,
    Logging,
    Mining,
}
