//! `/v2/pets` endpoint — Ranger pets.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::skills::SkillId;

/// A Ranger pet.
#[gw2_endpoint(path = "pets", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pet {
    pub id: PetId,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub skills: Vec<PetSkill>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetSkill {
    pub id: SkillId,
}
