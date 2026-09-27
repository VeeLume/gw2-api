//! `/v2/titles` endpoint — character titles.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::achievements::AchievementId;

/// A title, granted by achievements or by reaching an amount of AP.
#[gw2_endpoint(path = "titles", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Title {
    pub id: TitleId,
    /// The title as shown over a character.
    pub name: String,
    /// Deprecated by the API in favour of `achievements`; always equals its first entry.
    #[serde(default)]
    pub achievement: Option<AchievementId>,
    /// The achievements that grant this title. Empty for AP titles.
    #[serde(default)]
    pub achievements: Vec<AchievementId>,
    /// The account AP needed, for titles granted by total AP.
    #[serde(default)]
    pub ap_required: Option<u32>,
}
