//! `/v2/mailcarriers` endpoint — mail carrier skins.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// A mail carrier.
#[gw2_endpoint(path = "mailcarriers", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailCarrier {
    pub id: MailCarrierId,
    pub name: String,
    pub icon: String,
    pub order: u32,
    /// Items that unlock it; empty for the default carrier.
    pub unlock_items: Vec<ItemId>,
    #[serde(default)]
    pub flags: Vec<MailCarrierFlag>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MailCarrierFlag {
    /// The carrier every account has.
    Default,
}
