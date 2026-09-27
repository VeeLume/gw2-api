//! `/v2/masteries` endpoint — mastery tracks.

use std::fmt;

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

/// A mastery track (e.g. "Exalted Lore").
#[gw2_endpoint(path = "masteries", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mastery {
    pub id: MasteryId,
    pub name: String,
    /// How to unlock the track.
    pub requirement: String,
    /// Position within its region.
    pub order: u32,
    /// Background image URL.
    pub background: String,
    pub region: MasteryRegion,
    pub levels: Vec<MasteryLevel>,
}

/// One level of a mastery track.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryLevel {
    pub name: String,
    pub description: String,
    /// What the level lets you do.
    pub instruction: String,
    pub icon: String,
    /// Mastery points needed to train the level.
    pub point_cost: u32,
    /// Experience needed to train the level.
    pub exp_cost: u64,
}

/// Region of a mastery track or mastery point.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MasteryRegion {
    /// Core Tyria.
    Tyria,
    /// Heart of Thorns.
    Maguuma,
    /// Path of Fire.
    Desert,
    /// Icebrood Saga.
    Tundra,
    /// End of Dragons.
    Jade,
    /// Secrets of the Obscure.
    Sky,
    /// Janthir Wilds.
    Wild,
    /// Visions of Eternity.
    Magic,
}

/// Id of a single mastery point (not a track). Achievement rewards grant them;
/// `/v2/account/mastery/points` lists the unlocked ones; the continent floor tree
/// places them on the map (`continents::MasteryPointOnMap`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MasteryPointId(pub u32);

impl fmt::Display for MasteryPointId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
