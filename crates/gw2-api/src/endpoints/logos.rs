//! `/v2/logos` endpoint — ArenaNet logo assets.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A logo asset (image or video).
#[gw2_endpoint(path = "logos", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Logo {
    pub id: LogoId,
    pub url: String,
}
