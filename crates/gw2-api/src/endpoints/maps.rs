//! `/v2/maps` endpoint — maps, instances and PvP/WvW maps.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::continents::ContinentId;

/// A map.
#[gw2_endpoint(path = "maps", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Map {
    pub id: MapId,
    pub name: String,
    pub min_level: u32,
    pub max_level: u32,
    pub default_floor: i32,
    #[serde(rename = "type")]
    pub map_type: MapType,
    /// The continent floors the map is on (can be negative).
    pub floors: Vec<i32>,
    /// Missing on some instances.
    #[serde(default)]
    pub region_id: Option<u32>,
    #[serde(default)]
    pub region_name: Option<String>,
    #[serde(default)]
    pub continent_id: Option<ContinentId>,
    #[serde(default)]
    pub continent_name: Option<String>,
    /// Map coordinates: south-west and north-east corner.
    pub map_rect: [[i32; 2]; 2],
    /// Continent coordinates: north-west and south-east corner.
    pub continent_rect: [[i32; 2]; 2],
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MapType {
    Public,
    Instance,
    Tutorial,
    Pvp,
    JumpPuzzle,
    Center,
    RedHome,
    BlueHome,
    GreenHome,
    EdgeOfTheMists,
    /// The API sends `"Unknown"` as a real value (named apart from the catch-all).
    #[serde(rename = "Unknown")]
    UnknownMap,
}
