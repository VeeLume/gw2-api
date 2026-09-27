//! `/v2/account/wizardsvault/*` — the account's Wizard's Vault progress and purchases.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::account::AccountEndpoint;
use crate::endpoints::items::ItemId;
use crate::endpoints::wizardsvault::{
    WizardsVaultListingId, WizardsVaultListingType, WizardsVaultObjectiveId, WizardsVaultTrack,
};

/// Handle for `/v2/account/wizardsvault/*`. Access via `client.account().wizardsvault()`.
#[gw2_endpoint(path = "account/wizardsvault", namespace, auth, no_registry)]
pub struct AccountWizardsVault;

/// Today's objectives and the daily meta reward.
#[gw2_endpoint(path = "account/wizardsvault/daily", auth)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultDaily {
    pub meta_progress_current: u32,
    pub meta_progress_complete: u32,
    pub meta_reward_item_id: ItemId,
    /// Astral Acclaim for completing the meta.
    pub meta_reward_astral: u32,
    pub meta_reward_claimed: bool,
    pub objectives: Vec<WizardsVaultProgress>,
}

/// This week's objectives and the weekly meta reward.
#[gw2_endpoint(path = "account/wizardsvault/weekly", auth)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultWeekly {
    pub meta_progress_current: u32,
    pub meta_progress_complete: u32,
    pub meta_reward_item_id: ItemId,
    /// Astral Acclaim for completing the meta.
    pub meta_reward_astral: u32,
    pub meta_reward_claimed: bool,
    pub objectives: Vec<WizardsVaultProgress>,
}

/// The season's special objectives.
#[gw2_endpoint(path = "account/wizardsvault/special", auth)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultSpecial {
    pub objectives: Vec<WizardsVaultProgress>,
}

/// Progress on one objective.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WizardsVaultProgress {
    pub id: WizardsVaultObjectiveId,
    pub title: String,
    pub track: WizardsVaultTrack,
    pub acclaim: u32,
    pub progress_current: u32,
    pub progress_complete: u32,
    pub claimed: bool,
}

/// A shop reward with the account's purchase count.
#[gw2_endpoint(path = "account/wizardsvault/listings", auth, collection)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountWizardsVaultListing {
    pub id: WizardsVaultListingId,
    pub item_id: ItemId,
    /// The wiki calls this a string; the API sends a number.
    pub item_count: u32,
    #[serde(rename = "type")]
    pub listing_type: WizardsVaultListingType,
    pub cost: u32,
    /// Absent on unlimited rewards.
    #[serde(default)]
    pub purchased: Option<u32>,
    /// Absent on unlimited rewards.
    #[serde(default)]
    pub purchase_limit: Option<u32>,
}
