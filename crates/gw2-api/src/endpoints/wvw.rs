//! `/v2/wvw/*` endpoints — World vs. World reference data.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A World vs. World team id (e.g. `11001`), as in `/v2/wvw/matches`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WvwTeamId(pub u32);

impl std::fmt::Display for WvwTeamId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Handle for `/v2/wvw/*`. Access via `client.wvw()`.
#[gw2_endpoint(path = "wvw", namespace)]
pub struct Wvw;

/// A WvW rank title.
#[gw2_endpoint(path = "wvw/ranks", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwRank {
    pub id: WvwRankId,
    pub title: String,
    /// The WvW rank from which the title applies.
    pub min_rank: u32,
}

/// A WvW ability (e.g. "Guard Killer").
#[gw2_endpoint(path = "wvw/abilities", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwAbility {
    pub id: WvwAbilityId,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub ranks: Vec<WvwAbilityRank>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwAbilityRank {
    /// Ability points needed for this rank.
    pub cost: u32,
    pub effect: String,
}

/// The upgrade path of a WvW objective type.
#[gw2_endpoint(path = "wvw/upgrades", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwUpgrade {
    pub id: WvwUpgradeId,
    pub tiers: Vec<WvwUpgradeTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwUpgradeTier {
    /// E.g. "Secured".
    pub name: String,
    /// Dolyak deliveries needed to reach the tier.
    pub yaks_required: u32,
    pub upgrades: Vec<WvwUpgradeEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwUpgradeEntry {
    pub name: String,
    pub description: String,
    pub icon: String,
}
