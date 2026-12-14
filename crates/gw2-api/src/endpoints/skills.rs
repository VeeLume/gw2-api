//! `/v2/skills` endpoint — skills, and the fact types shared with `/v2/traits`.

use gw2_api_macros::{gw2_endpoint, gw2_enum, gw2_tagged_union};
use serde::{Deserialize, Serialize};

use crate::common::Profession;
use crate::endpoints::items::AttributeType;
use crate::endpoints::specializations::SpecializationId;
use crate::endpoints::traits::TraitId;

// ── Skill ─────────────────────────────────────────────────────────────────────

/// A skill.
///
/// Skills without a `type` (about half) are monster, bundle-internal or otherwise
/// not on a player skill bar; their bar-related fields are `None` or empty.
#[gw2_endpoint(path = "skills", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: SkillId,
    pub name: String,
    pub description: String,
    /// Missing on a few skills.
    #[serde(default)]
    pub icon: Option<String>,
    pub chat_link: String,
    #[serde(default, rename = "type")]
    pub skill_type: Option<SkillType>,
    #[serde(default)]
    pub weapon_type: Option<SkillWeaponType>,
    #[serde(default)]
    pub professions: Vec<Profession>,
    #[serde(default)]
    pub slot: Option<SkillSlot>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    /// Facts that change when a trait is equipped.
    #[serde(default)]
    pub traited_facts: Vec<Fact>,
    #[serde(default)]
    pub categories: Vec<SkillCategory>,
    /// Elementalist: the attunement the skill belongs to.
    #[serde(default)]
    pub attunement: Option<Attunement>,
    /// Weaver: the second attunement. Not on the wiki as of 2026-09-27.
    #[serde(default)]
    pub dual_attunement: Option<Attunement>,
    /// Energy or other resource cost (e.g. Revenant, Mesmer).
    #[serde(default)]
    pub cost: Option<u32>,
    /// Thief: initiative cost.
    #[serde(default)]
    pub initiative: Option<u32>,
    /// Thief: the offhand weapon for dual wield skills.
    #[serde(default)]
    pub dual_wield: Option<SkillWeaponType>,
    #[serde(default)]
    pub flip_skill: Option<SkillId>,
    #[serde(default)]
    pub next_chain: Option<SkillId>,
    #[serde(default)]
    pub prev_chain: Option<SkillId>,
    /// Engineer: the toolbelt skill of this skill.
    #[serde(default)]
    pub toolbelt_skill: Option<SkillId>,
    #[serde(default)]
    pub transform_skills: Vec<SkillId>,
    #[serde(default)]
    pub bundle_skills: Vec<SkillId>,
    #[serde(default)]
    pub flags: Vec<SkillFlag>,
    /// The specialization that grants the skill.
    #[serde(default)]
    pub specialization: Option<SpecializationId>,
    /// Skills this skill contains (e.g. Weaver dual attacks). Not on the wiki as of 2026-09-27.
    #[serde(default)]
    pub subskills: Vec<SubSkill>,
}

/// A skill contained in another skill.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubSkill {
    pub id: SkillId,
    #[serde(default)]
    pub attunement: Option<Attunement>,
    #[serde(default)]
    pub form: Option<SkillForm>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkillType {
    Bundle,
    Elite,
    Heal,
    Monster,
    Pet,
    Profession,
    Toolbelt,
    Transform,
    Utility,
    Weapon,
}

/// Weapon type of a skill. Skills spell some weapons differently from items
/// (`Longbow`, `Shortbow`, `Spear` vs `LongBow`, `ShortBow`, `Harpoon`).
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkillWeaponType {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
    LargeBundle,
    Longbow,
    Mace,
    Pistol,
    Rifle,
    Scepter,
    Shield,
    Shortbow,
    Spear,
    Speargun,
    Staff,
    Sword,
    Torch,
    Trident,
    Warhorn,
    /// The API sends `"None"`.
    #[serde(rename = "None")]
    NoWeapon,
    /// The API sends `"Nothing"` as well as `"None"`; the difference is undocumented.
    Nothing,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkillFlag {
    GroundTargeted,
    NoUnderwater,
}

/// Elementalist attunement.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Attunement {
    Fire,
    Water,
    Air,
    Earth,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkillForm {
    CelestialAvatar,
}

/// Skill category (e.g. `Shout`, `Signet`). The wiki gives an open list.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkillCategory {
    Arcane,
    Banner,
    Burst,
    Cantrip,
    CelestialAvatar,
    Clone,
    Conjure,
    Consecration,
    Corruption,
    Deception,
    DualWield,
    Elixir,
    Gadget,
    Glamour,
    Glyph,
    Kit,
    LegendaryAssassin,
    LegendaryDemon,
    LegendaryDragon,
    LegendaryDwarf,
    Manipulation,
    Mantra,
    Mark,
    Meditation,
    Minion,
    Overload,
    Phantasm,
    Physical,
    PrimalBurst,
    Rage,
    Shout,
    Signet,
    Spectral,
    Spirit,
    SpiritWeapon,
    Stance,
    StealthAttack,
    Survival,
    Symbol,
    Transform,
    Trap,
    Trick,
    Turret,
    Venom,
    Virtue,
    Ward,
    Well,
}

/// The slot a skill occupies on the skill bar. Also used by mount and profession skills.
///
/// `Elite`, `Heal` and `Toolbelt` occur in live data but are not on the wiki.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkillSlot {
    #[serde(rename = "Downed_1")]
    Downed1,
    #[serde(rename = "Downed_2")]
    Downed2,
    #[serde(rename = "Downed_3")]
    Downed3,
    #[serde(rename = "Downed_4")]
    Downed4,
    Elite,
    Heal,
    Pet,
    #[serde(rename = "Profession_1")]
    Profession1,
    #[serde(rename = "Profession_2")]
    Profession2,
    #[serde(rename = "Profession_3")]
    Profession3,
    #[serde(rename = "Profession_4")]
    Profession4,
    #[serde(rename = "Profession_5")]
    Profession5,
    Toolbelt,
    /// First skill of a transformation; no other `Transform_N` is in the data.
    #[serde(rename = "Transform_1")]
    Transform1,
    Utility,
    #[serde(rename = "Weapon_1")]
    Weapon1,
    #[serde(rename = "Weapon_2")]
    Weapon2,
    #[serde(rename = "Weapon_3")]
    Weapon3,
    #[serde(rename = "Weapon_4")]
    Weapon4,
    #[serde(rename = "Weapon_5")]
    Weapon5,
}

// ── Facts (shared with traits) ────────────────────────────────────────────────

/// One line of a skill or trait tooltip.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact {
    /// Missing on a few facts (e.g. `BuffArray`).
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    /// In `traited_facts`: the trait that enables this fact.
    #[serde(default)]
    pub requires_trait: Option<TraitId>,
    /// In `traited_facts`: the index in `facts` of the fact this one replaces.
    #[serde(default)]
    pub overrides: Option<u32>,
    #[serde(flatten)]
    pub kind: FactKind,
}

/// The type-specific part of a [`Fact`]. Serializes with a `"type"` field, like the API.
#[gw2_tagged_union]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum FactKind {
    /// `hit_count` is undocumented and rare.
    AttributeAdjust {
        value: Option<i32>,
        target: Option<FactAttribute>,
        hit_count: Option<u32>,
    },
    Buff {
        /// The boon or condition, e.g. `"Fury"`.
        status: Option<String>,
        description: Option<String>,
        /// Seconds.
        duration: Option<u32>,
        apply_count: Option<u32>,
    },
    /// Undocumented; carries only an icon.
    BuffArray {},
    /// Converts a share of one attribute into another (traits).
    BuffConversion {
        percent: u32,
        source: AttributeType,
        target: AttributeType,
    },
    ComboField {
        field_type: ComboFieldType,
    },
    /// `chance` is undocumented and rare.
    ComboFinisher {
        percent: u32,
        finisher_type: ComboFinisherType,
        chance: Option<u32>,
    },
    /// `dmg_multiplier` comes as an integer or a decimal.
    Damage {
        hit_count: u32,
        dmg_multiplier: f64,
    },
    Distance {
        distance: u32,
    },
    Duration {
        duration: u32,
    },
    /// Documented; no live occurrences as of 2026-09-27.
    Heal {
        hit_count: u32,
    },
    HealingAdjust {
        hit_count: u32,
    },
    NoData {},
    Number {
        value: u32,
    },
    /// `percent` can be negative and fractional; one skill uses `value` instead.
    Percent {
        percent: Option<f64>,
        value: Option<u32>,
    },
    PrefixedBuff {
        status: Option<String>,
        description: Option<String>,
        duration: Option<u32>,
        apply_count: Option<u32>,
        prefix: FactPrefix,
    },
    Radius {
        distance: u32,
    },
    Range {
        value: u32,
    },
    /// Seconds; fractional for some skills.
    Recharge {
        value: f64,
    },
    StunBreak {
        value: bool,
    },
    Time {
        duration: u32,
    },
    Unblockable {
        value: bool,
    },
    /// A fact without a `type` (e.g. "Life Force Cost" on some Necromancer skills).
    #[no_type]
    Untyped {
        percent: Option<f64>,
    },
    Unknown {
        type_: String,
    },
}

/// The buff shown in front of a `PrefixedBuff` fact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactPrefix {
    pub text: String,
    pub icon: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// The attribute an `AttributeAdjust` fact changes. Like [`AttributeType`], plus `None`.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactAttribute {
    AgonyResistance,
    BoonDuration,
    ConditionDamage,
    ConditionDuration,
    CritDamage,
    Healing,
    Power,
    Precision,
    Toughness,
    Vitality,
    #[serde(rename = "None")]
    NoAttribute,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComboFieldType {
    Air,
    Dark,
    Ethereal,
    Fire,
    Ice,
    Light,
    Lightning,
    Poison,
    Smoke,
    Water,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComboFinisherType {
    Blast,
    Leap,
    Projectile,
    Whirl,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facts_parse_by_type_and_without_one() {
        let facts: Vec<Fact> = serde_json::from_str(
            r#"[
                {"text":"Recharge","type":"Recharge","icon":"i","value":0.5},
                {"text":"Damage","type":"Damage","icon":"i","hit_count":1,"dmg_multiplier":1},
                {"text":"Radius","type":"Distance","icon":"i","distance":240,"requires_trait":325,"overrides":2},
                {"text":"Life Force Cost","icon":"i","percent":21}
            ]"#,
        )
        .unwrap();
        assert!(matches!(facts[0].kind, FactKind::Recharge { value } if value == 0.5));
        assert!(
            matches!(facts[1].kind, FactKind::Damage { hit_count: 1, dmg_multiplier } if dmg_multiplier == 1.0)
        );
        assert_eq!(facts[2].requires_trait.as_ref().map(|t| t.0), Some(325));
        assert!(matches!(facts[3].kind, FactKind::Untyped { percent: Some(p) } if p == 21.0));
    }
}
