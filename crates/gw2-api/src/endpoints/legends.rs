//! `/v2/legends` endpoint — Revenant legends.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::skills::SkillId;

/// A Revenant legend and its skills.
#[gw2_endpoint(path = "legends", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Legend {
    /// E.g. `"Legend1"`.
    pub id: LegendId,
    /// The legend's code in build template chat links.
    pub code: u32,
    /// The legend swap skill.
    pub swap: SkillId,
    pub heal: SkillId,
    pub elite: SkillId,
    pub utilities: Vec<SkillId>,
}
