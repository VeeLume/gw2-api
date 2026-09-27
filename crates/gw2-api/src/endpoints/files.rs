//! `/v2/files` endpoint — commonly used in-game icons.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A named icon asset (e.g. `map_complete`).
#[gw2_endpoint(path = "files", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    pub id: FileId,
    pub icon: String,
}
