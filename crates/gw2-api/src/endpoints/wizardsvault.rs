//! `/v2/wizardsvault` — the current Wizard's Vault season, its rewards and objectives.

use chrono::{DateTime, Utc};
use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// The current Wizard's Vault season.
#[gw2_endpoint(path = "wizardsvault")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultSeason {
    pub title: String,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub listings: Vec<WizardsVaultListingId>,
    pub objectives: Vec<WizardsVaultObjectiveId>,
}

/// A reward in the Wizard's Vault shop.
#[gw2_endpoint(path = "wizardsvault/listings", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultListing {
    pub id: WizardsVaultListingId,
    pub item_id: ItemId,
    pub item_count: u32,
    #[serde(rename = "type")]
    pub listing_type: WizardsVaultListingType,
    /// Astral Acclaim.
    pub cost: u32,
}

/// Where a reward sits in the shop.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WizardsVaultListingType {
    /// The banner at the top.
    Featured,
    Normal,
    /// The legacy rewards tab.
    Legacy,
}

/// A Wizard's Vault objective.
#[gw2_endpoint(path = "wizardsvault/objectives", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultObjective {
    pub id: WizardsVaultObjectiveId,
    pub title: String,
    pub track: WizardsVaultTrack,
    /// Astral Acclaim awarded.
    pub acclaim: u32,
}

/// The game mode an objective belongs to.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WizardsVaultTrack {
    Bonus,
    PvE,
    PvP,
    WvW,
}
