//! `/v2/guild/*` endpoints that don't need a guild id — permissions and upgrades.

use gw2_api_macros::{gw2_endpoint, gw2_enum, gw2_tagged_union};
use serde::{Deserialize, Serialize};

use crate::coin::Coin;
use crate::endpoints::items::ItemId;

/// A guild id (a GUID).
// TODO: fetchable once /v2/guild/:id is modelled.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GuildId(pub String);

impl std::fmt::Display for GuildId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Handle for `/v2/guild/*`. Access via `client.guild()`. (`/v2/guild` itself is a 404.)
#[gw2_endpoint(path = "guild", namespace, no_registry)]
pub struct Guild;

/// A guild rank permission (e.g. `ClaimableEditOptions`).
#[gw2_endpoint(path = "guild/permissions", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildPermission {
    pub id: GuildPermissionId,
    pub name: String,
    pub description: String,
}

/// A guild hall upgrade, decoration or consumable.
#[gw2_endpoint(path = "guild/upgrades", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildUpgrade {
    pub id: GuildUpgradeId,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub upgrade_type: GuildUpgradeType,
    pub icon: String,
    /// Build time (0 for instant).
    pub build_time: u32,
    /// Guild level needed.
    pub required_level: u32,
    /// Guild experience awarded when built.
    pub experience: u32,
    pub prerequisites: Vec<GuildUpgradeId>,
    pub costs: Vec<GuildUpgradeCost>,
    /// `BankBag` only: item slots of the guild bank tab.
    #[serde(default)]
    pub bag_max_items: Option<u32>,
    /// `BankBag` only: coin capacity of the guild bank tab.
    #[serde(default)]
    pub bag_max_coins: Option<Coin>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GuildUpgradeType {
    /// Mine capacity upgrades.
    AccumulatingCurrency,
    /// Guild bank tabs.
    BankBag,
    /// Permanent guild buffs.
    Boost,
    /// Guild WvW tactics.
    Claimable,
    /// Banners and guild siege.
    Consumable,
    /// Scribe-crafted decorations.
    Decoration,
    GuildHall,
    GuildHallExpedition,
    Hub,
    Queue,
    /// Permanent unlocks such as merchants.
    Unlock,
}

/// One cost of a guild upgrade. Serializes with a `"type"` field, like the API.
#[gw2_tagged_union]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum GuildUpgradeCost {
    Item { name: String, count: u32, item_id: ItemId },
    /// Guild-bound collectibles such as Guild Favor.
    Collectible { name: String, count: u32, item_id: ItemId },
    /// Guild currencies such as Aetherium; the API gives only the name.
    Currency { name: String, count: u32 },
    Coins { count: Coin },
    Unknown { type_: String },
}
