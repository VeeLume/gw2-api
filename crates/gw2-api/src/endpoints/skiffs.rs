//! `/v2/skiffs` endpoint — skiff skins.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::colors::DyeSlot;

/// A skiff skin.
#[gw2_endpoint(path = "skiffs", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skiff {
    pub id: SkiffId,
    pub name: String,
    pub icon: String,
    /// Default dye per channel.
    pub dye_slots: Vec<DyeSlot>,
}
