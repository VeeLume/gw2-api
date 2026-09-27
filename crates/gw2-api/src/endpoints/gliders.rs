//! `/v2/gliders` endpoint — glider skins.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::colors::ColorId;
use crate::endpoints::items::ItemId;

/// A glider skin.
#[gw2_endpoint(path = "gliders", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Glider {
    pub id: GliderId,
    pub name: String,
    /// May contain `<c=@…>` markup.
    pub description: String,
    pub icon: String,
    pub order: u32,
    /// Items that unlock the glider. Missing on 2 gliders as of 2026-09-27.
    #[serde(default)]
    pub unlock_items: Vec<ItemId>,
    /// Default dye per channel; empty for gliders without dye channels.
    pub default_dyes: Vec<ColorId>,
}
