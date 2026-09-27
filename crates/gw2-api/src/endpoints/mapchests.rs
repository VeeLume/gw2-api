//! `/v2/mapchests` endpoint — daily hero's choice chests.
//!
//! The endpoint only lists ids; `/v2/account/mapchests` reports which were opened today.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A map meta reward chest that can be opened once per day (e.g. `amnytas_heros_choice_chest`).
#[gw2_endpoint(path = "mapchests", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapChest {
    pub id: MapChestId,
}
