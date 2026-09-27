//! `/v2/continents` endpoint — continents (Tyria, the Mists).

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

/// A continent.
// TODO: the floor tree below it (continents/:id/floors/:floor/regions/:region/maps/:map,
//       with points of interest, hearts, hero challenges, sectors, adventures and
//       mastery insights) is not modelled yet. Not separate routes in /v2.json.
#[gw2_endpoint(path = "continents", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Continent {
    pub id: ContinentId,
    pub name: String,
    /// Width and height.
    pub continent_dims: [u32; 2],
    /// Zoom levels of the map tile service.
    pub min_zoom: u32,
    pub max_zoom: u32,
    /// Floor ids (can be negative).
    pub floors: Vec<i32>,
}
