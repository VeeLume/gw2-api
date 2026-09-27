//! `/v2/dailycrafting` endpoint — time-gated daily crafts.
//!
//! The endpoint only lists ids; `/v2/account/dailycrafting` reports which were crafted today.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A once-per-day craft (e.g. `charged_quartz_crystal`).
#[gw2_endpoint(path = "dailycrafting", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyCraft {
    pub id: DailyCraftId,
}
