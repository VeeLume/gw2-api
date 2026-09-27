//! `/v2/worlds` endpoint — game worlds (servers).

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

/// A world (server).
#[gw2_endpoint(path = "worlds", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct World {
    pub id: WorldId,
    pub name: String,
    pub population: WorldPopulation,
}

impl World {
    /// The region, from the first digit of the id (1 = North America, 2 = Europe).
    pub fn region(&self) -> Option<WorldRegion> {
        match self.id.0 / 1000 {
            1 => Some(WorldRegion::NorthAmerica),
            2 => Some(WorldRegion::Europe),
            _ => None,
        }
    }
}

/// Population level of a world.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WorldPopulation {
    Low,
    Medium,
    High,
    VeryHigh,
    Full,
}

/// Region a world belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldRegion {
    NorthAmerica,
    Europe,
}
