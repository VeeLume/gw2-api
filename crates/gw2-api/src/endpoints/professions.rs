//! `/v2/professions` endpoint — professions with their weapons, skills and training.

use std::collections::HashMap;

use gw2_api_macros::{gw2_endpoint, gw2_enum, gw2_tagged_union};
use serde::{Deserialize, Serialize};

use crate::common::Profession;
use crate::endpoints::skills::{Attunement, SkillId, SkillSlot, SkillType, SkillWeaponType};
use crate::endpoints::specializations::SpecializationId;
use crate::endpoints::traits::TraitId;

/// A profession. Keyed by [`Profession`]: `client.professions().get(Profession::Guardian)`.
#[gw2_endpoint(path = "professions", id_type = Profession, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfessionInfo {
    pub id: Profession,
    pub name: String,
    /// The profession's code in build template chat links.
    pub code: u32,
    pub icon: String,
    pub icon_big: String,
    pub specializations: Vec<SpecializationId>,
    /// Hero panel training tracks.
    pub training: Vec<Training>,
    /// Weapons the profession can wield, with their skills.
    pub weapons: HashMap<SkillWeaponType, ProfessionWeapon>,
    #[serde(default)]
    pub flags: Vec<ProfessionFlag>,
    /// Utility, heal, elite and profession mechanic skills.
    pub skills: Vec<ProfessionSkill>,
    /// `(palette id, skill)` pairs, for decoding build template chat links.
    pub skills_by_palette: Vec<(u32, SkillId)>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProfessionFlag {
    NoRacialSkills,
    NoWeaponSwap,
}

/// A training track in the hero panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Training {
    pub id: u32,
    pub category: TrainingCategory,
    pub name: String,
    pub track: Vec<TrainingStep>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TrainingCategory {
    Skills,
    Specializations,
    EliteSpecializations,
}

/// One unlock in a training track. Serializes with a `"type"` field, like the API.
#[gw2_tagged_union]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum TrainingStep {
    /// `cost` is in hero points.
    Skill {
        cost: u32,
        skill_id: SkillId,
    },
    Trait {
        cost: u32,
        trait_id: TraitId,
    },
    Unknown {
        type_: String,
    },
}

/// A weapon of a profession.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfessionWeapon {
    /// The elite specialization that unlocks the weapon, if any.
    #[serde(default)]
    pub specialization: Option<SpecializationId>,
    pub flags: Vec<WeaponFlag>,
    pub skills: Vec<WeaponSkill>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WeaponFlag {
    Mainhand,
    Offhand,
    TwoHand,
    Aquatic,
}

/// A skill of a weapon.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponSkill {
    pub id: SkillId,
    pub slot: SkillSlot,
    /// Thief dual wield: the offhand weapon this skill needs.
    #[serde(default)]
    pub offhand: Option<SkillWeaponType>,
    /// Elementalist: the attunement the skill belongs to.
    #[serde(default)]
    pub attunement: Option<Attunement>,
}

/// A non-weapon skill of a profession.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfessionSkill {
    pub id: SkillId,
    pub slot: SkillSlot,
    #[serde(rename = "type")]
    pub skill_type: SkillType,
    #[serde(default)]
    pub attunement: Option<Attunement>,
    /// Undocumented; a profession name on some skills.
    #[serde(default)]
    pub source: Option<Profession>,
}
