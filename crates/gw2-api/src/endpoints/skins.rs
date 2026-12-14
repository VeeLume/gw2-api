//! `/v2/skins` endpoint — wardrobe skins.

use std::collections::HashMap;

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::common::Rarity;
use crate::endpoints::colors::DyeSlot;
use crate::endpoints::items::{ArmorType, DamageType, GatheringType, ItemRestriction, WeightClass};

/// A wardrobe skin.
///
/// `details` is parsed according to `type` (Armor, Weapon, Gathering; Back skins have none).
/// `remote = "Self"` turns the derives into inherent functions that the hand-written
/// trait impls below wrap, as for `Item`.
#[gw2_endpoint(path = "skins", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Skin {
    pub id: SkinId,
    pub name: String,
    #[serde(rename = "type")]
    pub skin_type: SkinType,
    #[serde(default)]
    pub flags: Vec<SkinFlag>,
    /// Races that can wear the skin; empty for all.
    #[serde(default)]
    pub restrictions: Vec<ItemRestriction>,
    pub rarity: Rarity,
    /// Missing on a few skins.
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// Filled by the `Deserialize` impl below, according to `skin_type`.
    #[serde(default, skip_deserializing)]
    pub details: Option<SkinDetails>,
}

impl Serialize for Skin {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Skin::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for Skin {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut v = Value::deserialize(d)?;
        let raw_details = v.as_object_mut().and_then(|m| m.remove("details"));
        let mut skin = if crate::ignored::active() {
            let mut report =
                |path: serde_ignored::Path| crate::ignored::report(format!("Skin.{path}"));
            Skin::deserialize(serde_ignored::Deserializer::new(v, &mut report))
        } else {
            Skin::deserialize(v)
        }
        .map_err(serde::de::Error::custom)?;
        skin.details = raw_details
            .filter(|d| !d.is_null())
            .map(|d| SkinDetails::for_skin_type(&skin.skin_type, d))
            .transpose()
            .map_err(serde::de::Error::custom)?;
        Ok(skin)
    }
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkinType {
    Armor,
    Back,
    Gathering,
    Weapon,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkinFlag {
    ShowInWardrobe,
    /// Free to apply.
    NoCost,
    HideIfLocked,
    /// The skin's rarity differs from the item's.
    OverrideRarity,
}

/// Type-specific skin details.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum SkinDetails {
    Armor(ArmorSkinDetails),
    Weapon(WeaponSkinDetails),
    Gathering(GatheringSkinDetails),
    /// Details on a skin type without a details struct.
    Unknown(Value),
}

impl SkinDetails {
    /// Parse a `details` object for a skin of the given type.
    pub fn for_skin_type(skin_type: &SkinType, v: Value) -> Result<Self, serde_json::Error> {
        use crate::ignored::from_value;
        Ok(match skin_type {
            SkinType::Armor => Self::Armor(from_value("SkinDetails::Armor", v)?),
            SkinType::Weapon => Self::Weapon(from_value("SkinDetails::Weapon", v)?),
            SkinType::Gathering => Self::Gathering(from_value("SkinDetails::Gathering", v)?),
            _ => Self::Unknown(v),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArmorSkinDetails {
    #[serde(rename = "type")]
    pub armor_type: ArmorType,
    pub weight_class: WeightClass,
    /// Missing on some armor skins, though the wiki marks it required.
    #[serde(default)]
    pub dye_slots: Option<SkinDyeSlots>,
}

/// Default dyes per channel; `None` for a channel that can't be dyed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinDyeSlots {
    pub default: Vec<Option<DyeSlot>>,
    /// Per race and gender, where the channels differ from `default`.
    #[serde(default)]
    pub overrides: HashMap<RaceGender, Vec<Option<DyeSlot>>>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RaceGender {
    AsuraMale,
    AsuraFemale,
    CharrMale,
    CharrFemale,
    HumanMale,
    HumanFemale,
    NornMale,
    NornFemale,
    SylvariMale,
    SylvariFemale,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponSkinDetails {
    #[serde(rename = "type")]
    pub weapon_type: SkinWeaponType,
    pub damage_type: DamageType,
}

/// Weapon type of a skin. Skins spell `Longbow`, `Shortbow` and `Spear` like skills,
/// unlike items (`LongBow`, `ShortBow`, `Harpoon`), and add bundles and toys.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SkinWeaponType {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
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
    LargeBundle,
    SmallBundle,
    Toy,
    ToyTwoHanded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatheringSkinDetails {
    #[serde(rename = "type")]
    pub tool_type: GatheringType,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skin(skin_type: &str, details: &str) -> String {
        format!(
            r#"{{"id":1,"name":"x","type":"{skin_type}","flags":["ShowInWardrobe"],"restrictions":[],"rarity":"Basic","icon":"i"{details}}}"#
        )
    }

    #[test]
    fn details_follow_the_skin_type() {
        let armor: Skin = serde_json::from_str(&skin("Armor", r#","details":{"type":"Leggings","weight_class":"Heavy",
            "dye_slots":{"default":[{"color_id":19,"material":"metal"},null],"overrides":{"CharrMale":[null,null]}}}"#)).unwrap();
        match armor.details {
            Some(SkinDetails::Armor(a)) => {
                let dyes = a.dye_slots.unwrap();
                assert_eq!(dyes.default[0].as_ref().unwrap().color_id.0, 19);
                assert!(dyes.default[1].is_none());
                assert_eq!(dyes.overrides[&RaceGender::CharrMale].len(), 2);
            }
            other => panic!("expected Armor, got {other:?}"),
        }

        let weapon: Skin = serde_json::from_str(&skin(
            "Weapon",
            r#","details":{"type":"Longbow","damage_type":"Physical"}"#,
        ))
        .unwrap();
        assert!(
            matches!(weapon.details, Some(SkinDetails::Weapon(ref w)) if w.weapon_type == SkinWeaponType::Longbow)
        );

        let back: Skin = serde_json::from_str(&skin("Back", "")).unwrap();
        assert!(back.details.is_none());

        // Serialize keeps `details`, so a round trip works.
        let again: Skin = serde_json::from_value(serde_json::to_value(&weapon).unwrap()).unwrap();
        assert!(matches!(again.details, Some(SkinDetails::Weapon(_))));
    }
}
