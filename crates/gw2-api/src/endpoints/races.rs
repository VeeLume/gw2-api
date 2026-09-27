//! `/v2/races` endpoint — playable races.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::skills::SkillId;

/// A playable race.
#[gw2_endpoint(path = "races", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Race {
    /// E.g. `"Human"`.
    pub id: RaceId,
    /// Localized name. Not on the wiki as of 2026-09-27.
    pub name: String,
    /// Racial skills.
    pub skills: Vec<SkillId>,
}
