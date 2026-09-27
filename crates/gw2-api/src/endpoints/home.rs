//! `/v2/home/*` endpoints — home instance cats and gathering nodes.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// Handle for `/v2/home/*`. Access via `client.home()`.
#[gw2_endpoint(path = "home", namespace)]
pub struct Home;

/// A home instance cat (Hungry Cat scavenger hunt).
#[gw2_endpoint(path = "home/cats", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeCat {
    pub id: HomeCatId,
    /// What the cat wants, e.g. `"chicken"`.
    pub hint: String,
}

/// A gathering node or other unlockable in the home instance.
#[gw2_endpoint(path = "home/nodes", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeNode {
    /// E.g. `"advanced_cloth_rack"`.
    pub id: HomeNodeId,
}
