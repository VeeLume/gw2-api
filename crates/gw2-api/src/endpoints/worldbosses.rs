//! `/v2/worldbosses` endpoint — world bosses with a daily reward.
//!
//! The endpoint only lists ids; `/v2/account/worldbosses` reports which were killed today.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A world boss (e.g. `admiral_taidha_covington`).
#[gw2_endpoint(path = "worldbosses", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldBoss {
    pub id: WorldBossId,
}
