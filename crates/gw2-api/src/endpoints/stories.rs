//! `/v2/stories` and `/v2/stories/seasons` — story journal entries; `/v2/quests` — their steps.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::races::RaceId;

/// A story (e.g. "My Story", a Living World episode).
#[gw2_endpoint(path = "stories", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Story {
    pub id: StoryId,
    pub season: StorySeasonId,
    pub name: String,
    pub description: String,
    /// In-game date, e.g. `"1325 AE"`.
    pub timeline: String,
    pub level: u32,
    pub order: u32,
    pub chapters: Vec<StoryChapter>,
    /// Only for these races (personal story); empty for all.
    #[serde(default)]
    pub races: Vec<RaceId>,
    #[serde(default)]
    pub flags: Vec<StoryFlag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryChapter {
    pub name: String,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StoryFlag {
    RequiresUnlock,
}

/// A story season (e.g. "Living World Season 2").
#[gw2_endpoint(path = "stories/seasons", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorySeason {
    /// A GUID.
    pub id: StorySeasonId,
    pub name: String,
    pub order: u32,
    pub stories: Vec<StoryId>,
}

/// A story step (mission).
#[gw2_endpoint(path = "quests", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quest {
    pub id: QuestId,
    pub name: String,
    pub level: u32,
    pub story: StoryId,
    pub goals: Vec<QuestGoal>,
}

/// One goal of a quest, as shown while active and once completed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestGoal {
    pub active: String,
    pub complete: String,
}
