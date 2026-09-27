//! `/v2/emblem/*` endpoints — guild emblem layers.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// Handle for `/v2/emblem/*`. Access via `client.emblem()`.
#[gw2_endpoint(path = "emblem", namespace)]
pub struct Emblem;

/// An emblem foreground, as image layers to stack.
#[gw2_endpoint(path = "emblem/foregrounds", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmblemForeground {
    pub id: EmblemForegroundId,
    pub layers: Vec<String>,
}

/// An emblem background, as image layers to stack.
#[gw2_endpoint(path = "emblem/backgrounds", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmblemBackground {
    pub id: EmblemBackgroundId,
    pub layers: Vec<String>,
}
