//! `/v2/raids` endpoint — raids, their wings and encounters.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

/// A raid.
#[gw2_endpoint(path = "raids", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Raid {
    /// E.g. `"forsaken_thicket"`.
    pub id: RaidId,
    pub wings: Vec<RaidWing>,
}

/// One wing of a raid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaidWing {
    /// E.g. `"spirit_vale"`.
    pub id: String,
    pub events: Vec<RaidEvent>,
}

/// An encounter in a wing. Its id is what `/v2/account/raids` reports as cleared.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaidEvent {
    /// E.g. `"vale_guardian"`.
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: RaidEventType,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RaidEventType {
    Boss,
    Checkpoint,
}
