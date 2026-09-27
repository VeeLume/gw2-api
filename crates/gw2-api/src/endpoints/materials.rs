//! `/v2/materials` endpoint — material storage categories.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// A material storage category (e.g. "Cooking Materials").
#[gw2_endpoint(path = "materials", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialCategory {
    pub id: MaterialCategoryId,
    pub name: String,
    /// The items stored in this category.
    pub items: Vec<ItemId>,
    /// Position of the category in the material storage.
    pub order: u32,
}
