//! `/v2/dungeons` endpoint — dungeons and their paths.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

/// A dungeon.
#[gw2_endpoint(path = "dungeons", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dungeon {
    /// E.g. `"ascalonian_catacombs"`.
    pub id: DungeonId,
    pub paths: Vec<DungeonPath>,
}

/// One path of a dungeon. Its id is what `/v2/account/dungeons` reports as completed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DungeonPath {
    /// E.g. `"ac_story"`.
    pub id: String,
    #[serde(rename = "type")]
    pub path_type: DungeonPathType,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DungeonPathType {
    Story,
    Explorable,
}
