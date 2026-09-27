//! `/v2/itemstats` endpoint — stat combinations (e.g. "Berserker's").

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::AttributeType;

/// A stat combination.
#[gw2_endpoint(path = "itemstats", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemStat {
    pub id: ItemStatId,
    pub name: String,
    pub attributes: Vec<ItemStatAttribute>,
}

/// One attribute of a stat combination. The bonus on an item is
/// `value + multiplier * attribute_adjustment` of the item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemStatAttribute {
    pub attribute: AttributeType,
    pub multiplier: f64,
    pub value: u32,
}
