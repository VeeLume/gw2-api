//! `/v2/quaggans` endpoint — quaggan images.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A quaggan image.
#[gw2_endpoint(path = "quaggans", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quaggan {
    pub id: QuagganId,
    pub url: String,
}
