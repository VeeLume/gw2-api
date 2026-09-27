//! `/v2/finishers` endpoint — finishing moves.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// A finisher.
#[gw2_endpoint(path = "finishers", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finisher {
    pub id: FinisherId,
    pub name: String,
    pub icon: String,
    pub order: u32,
    /// How to unlock it (may contain `<c=@…>` markup).
    pub unlock_details: String,
    /// Items that unlock it; empty for e.g. PvP rank finishers.
    pub unlock_items: Vec<ItemId>,
}
