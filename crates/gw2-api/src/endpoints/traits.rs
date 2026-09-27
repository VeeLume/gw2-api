//! `/v2/traits` endpoint — specialization traits.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::skills::{Fact, SkillCategory, SkillFlag, SkillId};
use crate::endpoints::specializations::SpecializationId;

/// A trait of a specialization.
#[gw2_endpoint(path = "traits", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trait {
    pub id: TraitId,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub specialization: SpecializationId,
    /// Tier within the specialization (1–3; 0 for the elite specialization weapon trait).
    pub tier: u32,
    /// Position within the tier.
    pub order: u32,
    pub slot: TraitSlot,
    #[serde(default)]
    pub facts: Vec<Fact>,
    /// Facts that change when another trait is also equipped.
    #[serde(default)]
    pub traited_facts: Vec<Fact>,
    /// Skills the trait grants or modifies.
    #[serde(default)]
    pub skills: Vec<TraitSkill>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TraitSlot {
    Major,
    Minor,
}

/// A skill embedded in a trait, with the trait's version of its facts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitSkill {
    pub id: SkillId,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub chat_link: String,
    #[serde(default)]
    pub flags: Vec<SkillFlag>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    #[serde(default)]
    pub traited_facts: Vec<Fact>,
    #[serde(default)]
    pub categories: Vec<SkillCategory>,
}
