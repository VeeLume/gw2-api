//! `/v2/pvp/*` endpoints — PvP reference data.

use std::collections::HashMap;

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::finishers::FinisherId;
use crate::endpoints::items::{AttributeType, ItemId};

/// Handle for `/v2/pvp/*`. Access via `client.pvp()`.
#[gw2_endpoint(path = "pvp", namespace)]
pub struct Pvp;

/// A PvP amulet.
#[gw2_endpoint(path = "pvp/amulets", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpAmulet {
    pub id: PvpAmuletId,
    pub name: String,
    pub icon: String,
    /// Attribute bonuses the amulet gives.
    pub attributes: HashMap<AttributeType, u32>,
}

/// A PvP rank (e.g. "Rabbit") and the finisher it unlocks.
#[gw2_endpoint(path = "pvp/ranks", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpRank {
    pub id: PvpRankId,
    pub finisher_id: FinisherId,
    pub name: String,
    pub icon: String,
    pub min_rank: u32,
    pub max_rank: u32,
    pub levels: Vec<PvpRankLevel>,
}

/// Rank points needed per level band of a PvP rank.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpRankLevel {
    pub min_rank: u32,
    pub max_rank: u32,
    pub points: u32,
}

/// A Mist Champion (Stronghold hero).
#[gw2_endpoint(path = "pvp/heroes", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpHero {
    /// A GUID.
    pub id: PvpHeroId,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub hero_type: PvpHeroType,
    pub stats: PvpHeroStats,
    /// Image URLs for the hero selection screen.
    pub overlay: String,
    pub underlay: String,
    pub skins: Vec<PvpHeroSkin>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpHeroType {
    #[serde(rename = "Offensive Hero")]
    Offensive,
    #[serde(rename = "Defensive Hero")]
    Defensive,
    #[serde(rename = "Specialist Hero")]
    Specialist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpHeroStats {
    pub offense: u32,
    pub defense: u32,
    pub speed: u32,
}

/// A skin of a Mist Champion. Its id is what `/v2/account/pvp/heroes` lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpHeroSkin {
    pub id: u32,
    pub name: String,
    pub icon: String,
    /// Whether this is the hero's default skin.
    pub default: bool,
    pub unlock_items: Vec<ItemId>,
}
