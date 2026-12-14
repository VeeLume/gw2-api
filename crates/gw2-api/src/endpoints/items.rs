//! `/v2/items` endpoint — types, IDs, and endpoint handle.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::coin::{Coin, coin_from_u32};
use crate::common::{GameType, ItemFlag, Rarity};
use crate::endpoints::colors::ColorId;
use crate::endpoints::guild::GuildUpgradeId;
use crate::endpoints::itemstats::ItemStatId;
use crate::endpoints::recipes::RecipeId;
use crate::endpoints::skins::SkinId;

// ── Item ──────────────────────────────────────────────────────────────────────

/// A GW2 item.
///
/// `details` is parsed according to the outer `type` (see [`ItemDetails::for_item_type`]),
/// because several inner detail types (`"Immediate"`, `"Default"`) are shared between
/// item categories. `remote = "Self"` turns the derives into inherent functions that
/// the hand-written trait impls below wrap.
#[gw2_endpoint(path = "items", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Item {
    pub id: ItemId,
    pub chat_link: String,
    pub name: String,
    pub icon: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub item_type: ItemType,
    pub rarity: Rarity,
    pub level: u32,
    #[serde(deserialize_with = "coin_from_u32")]
    pub vendor_value: Coin,
    #[serde(default)]
    pub default_skin: Option<SkinId>,
    #[serde(default)]
    pub flags: Vec<ItemFlag>,
    #[serde(default)]
    pub game_types: Vec<GameType>,
    #[serde(default)]
    pub restrictions: Vec<ItemRestriction>,
    #[serde(default)]
    pub upgrades_into: Vec<ItemUpgrade>,
    #[serde(default)]
    pub upgrades_from: Vec<ItemUpgrade>,
    /// Type-specific details, keyed by `item_type`. Filled in by the hand-written
    /// `Deserialize` impl below, which knows the outer type.
    #[serde(skip_deserializing)]
    pub details: Option<ItemDetails>,
}

impl Serialize for Item {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Item::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for Item {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut v = Value::deserialize(d)?;
        let raw_details = v.as_object_mut().and_then(|m| m.remove("details"));
        let mut item = if crate::ignored::active() {
            let mut report =
                |path: serde_ignored::Path| crate::ignored::report(format!("Item.{path}"));
            Item::deserialize(serde_ignored::Deserializer::new(v, &mut report))
        } else {
            Item::deserialize(v)
        }
        .map_err(serde::de::Error::custom)?;
        item.details = raw_details
            .filter(|d| !d.is_null())
            .map(|d| ItemDetails::for_item_type(&item.item_type, d))
            .transpose()
            .map_err(serde::de::Error::custom)?;
        Ok(item)
    }
}

/// Item type discriminator (from the item's top-level `"type"` field).
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemType {
    Armor,
    Back,
    Bag,
    Consumable,
    Container,
    CraftingMaterial,
    Gathering,
    Gizmo,
    JadeTechModule,
    Key,
    MiniPet,
    PowerCore,
    Relic,
    SensoryArray,
    ServiceChip,
    Tool,
    Trait,
    Trinket,
    Trophy,
    UpgradeComponent,
    Weapon,
}

/// Race/profession restrictions on an item.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemRestriction {
    Asura,
    Charr,
    Female,
    Human,
    Norn,
    Revenant,
    Sylvari,
    Elementalist,
    Engineer,
    Guardian,
    Mesmer,
    Necromancer,
    Ranger,
    Thief,
    Warrior,
}

/// How an item can be upgraded into another.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemUpgrade {
    pub upgrade: UpgradeMethod,
    #[serde(rename = "item_id")]
    pub item: ItemId,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpgradeMethod {
    Attunement,
    Infusion,
}

// ── Subobjects ────────────────────────────────────────────────────────────────

/// An infusion slot on gear.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfusionSlot {
    #[serde(default)]
    pub flags: Vec<InfusionSlotFlag>,
    #[serde(default, rename = "item_id")]
    pub item: Option<ItemId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InfusionSlotFlag {
    Enrichment,
    Infusion,
}

/// Infix upgrade — stat bonuses applied by an upgrade component.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfixUpgrade {
    /// Itemstat id resolvable via `/v2/itemstats`.
    #[serde(default, rename = "id")]
    pub itemstat: Option<ItemStatId>,
    #[serde(default)]
    pub attributes: Vec<AttributeBonus>,
    #[serde(default)]
    pub buff: Option<InfixBuff>,
}

/// A single attribute bonus within an infix upgrade.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttributeBonus {
    pub attribute: AttributeType,
    pub modifier: i32,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttributeType {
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
}

/// Additional buff effect in an infix upgrade.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfixBuff {
    #[serde(default, rename = "skill_id")]
    pub skill: Option<crate::endpoints::skills::SkillId>,
    pub description: Option<String>,
}

/// `Option<ItemId>` that also accepts `""` as `None`.
fn item_id_or_empty<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<ItemId>, D::Error> {
    match Option::<Value>::deserialize(d)? {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.is_empty() => Ok(None),
        Some(v) => ItemId::deserialize(v)
            .map(Some)
            .map_err(serde::de::Error::custom),
    }
}

// ── ItemDetails ───────────────────────────────────────────────────────────────

/// Type-specific item details.
///
/// Serialized as `{"type":"<subtype>", ...}` within the `details` JSON object.
/// The outer item `"type"` field (e.g. `"Weapon"`, `"Armor"`) selects which
/// variant to use; the inner `"type"` field carries the sub-discriminator
/// (e.g. `"LongBow"`, `"Coat"`).
///
/// There is no `Deserialize` impl on purpose: the inner `"type"` alone is ambiguous
/// (`"Immediate"`, `"Default"`), so a details object can only be parsed together
/// with the outer item type. Use [`ItemDetails::for_item_type`], or deserialize the
/// whole [`Item`].
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum ItemDetails {
    Armor(ArmorDetails),
    Back(BackDetails),
    Bag(BagDetails),
    Consumable(ConsumableDetails),
    Container(ContainerDetails),
    Gathering(GatheringDetails),
    Gizmo(GizmoDetails),
    MiniPet(MiniPetDetails),
    Tool(ToolDetails),
    Trinket(TrinketDetails),
    UpgradeComponent(UpgradeComponentDetails),
    Weapon(WeaponDetails),
    /// The details of an item type that has no details struct here (none is known to
    /// send any), kept as raw JSON.
    Unknown(Value),
}

impl ItemDetails {
    /// Parse a `details` object for an item of the given outer type.
    ///
    /// This is how [`Item`] parses its details. The inner `"type"` alone is ambiguous:
    /// `"Immediate"` is used by both consumables and containers, `"Default"` by
    /// containers, gizmos and upgrade components. Item types without a dedicated
    /// details struct yield [`ItemDetails::Unknown`]; `check` reports those as an
    /// ignored field.
    pub fn for_item_type(item_type: &ItemType, v: Value) -> Result<Self, serde_json::Error> {
        use crate::ignored::from_value;
        Ok(match item_type {
            ItemType::Armor => Self::Armor(from_value("ItemDetails::Armor", v)?),
            ItemType::Back => Self::Back(from_value("ItemDetails::Back", v)?),
            ItemType::Bag => Self::Bag(from_value("ItemDetails::Bag", v)?),
            ItemType::Consumable => Self::Consumable(from_value("ItemDetails::Consumable", v)?),
            ItemType::Container => Self::Container(from_value("ItemDetails::Container", v)?),
            ItemType::Gathering => Self::Gathering(from_value("ItemDetails::Gathering", v)?),
            ItemType::Gizmo => Self::Gizmo(from_value("ItemDetails::Gizmo", v)?),
            ItemType::MiniPet => Self::MiniPet(from_value("ItemDetails::MiniPet", v)?),
            ItemType::Tool => Self::Tool(from_value("ItemDetails::Tool", v)?),
            ItemType::Trinket => Self::Trinket(from_value("ItemDetails::Trinket", v)?),
            ItemType::UpgradeComponent => {
                Self::UpgradeComponent(from_value("ItemDetails::UpgradeComponent", v)?)
            }
            ItemType::Weapon => Self::Weapon(from_value("ItemDetails::Weapon", v)?),
            other => {
                tracing::warn!(item_type = ?other, "details on an item type without a details model");
                crate::ignored::report(format!("ItemDetails::{other:?}"));
                Self::Unknown(v)
            }
        })
    }
}

// ── Armor ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArmorDetails {
    #[serde(rename = "type")]
    pub armor_type: ArmorType,
    pub weight_class: WeightClass,
    pub defense: u32,
    #[serde(default)]
    pub infusion_slots: Vec<InfusionSlot>,
    #[serde(default)]
    pub attribute_adjustment: f64,
    #[serde(default)]
    pub infix_upgrade: Option<InfixUpgrade>,
    #[serde(default)]
    pub suffix_item_id: Option<ItemId>,
    /// Second upgrade slot (two-handed weapons). Absent, `""` on older schemas, or an item id.
    #[serde(default, deserialize_with = "item_id_or_empty")]
    pub secondary_suffix_item_id: Option<ItemId>,
    #[serde(default)]
    pub stat_choices: Vec<ItemStatId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArmorType {
    Boots,
    Coat,
    Gloves,
    Helm,
    HelmAquatic,
    Leggings,
    Shoulders,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WeightClass {
    Heavy,
    Medium,
    Light,
    Clothing,
}

// ── Back item ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackDetails {
    #[serde(default)]
    pub infusion_slots: Vec<InfusionSlot>,
    #[serde(default)]
    pub attribute_adjustment: f64,
    #[serde(default)]
    pub infix_upgrade: Option<InfixUpgrade>,
    #[serde(default)]
    pub suffix_item_id: Option<ItemId>,
    /// Second upgrade slot (two-handed weapons). Absent, `""` on older schemas, or an item id.
    #[serde(default, deserialize_with = "item_id_or_empty")]
    pub secondary_suffix_item_id: Option<ItemId>,
    #[serde(default)]
    pub stat_choices: Vec<ItemStatId>,
}

// ── Bag ───────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BagDetails {
    pub size: u32,
    pub no_sell_or_sort: bool,
}

// ── Consumable ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumableDetails {
    #[serde(rename = "type")]
    pub consumable_type: ConsumableType,
    pub description: Option<String>,
    pub duration_ms: Option<u64>,
    pub unlock_type: Option<UnlockType>,
    pub color_id: Option<ColorId>,
    pub recipe_id: Option<RecipeId>,
    #[serde(default)]
    pub extra_recipe_ids: Vec<RecipeId>,
    pub guild_upgrade_id: Option<GuildUpgradeId>,
    pub apply_count: Option<u32>,
    pub name: Option<String>,
    pub icon: Option<String>,
    #[serde(default)]
    pub skins: Vec<SkinId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConsumableType {
    AppearanceChange,
    Booze,
    ContractNpc,
    Currency,
    Food,
    Generic,
    Halloween,
    Immediate,
    Megaphone,
    MountRandomUnlock,
    RandomUnlock,
    TeleportToFriend,
    Transmutation,
    Unlock,
    UpgradeRemoval,
    Utility,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnlockType {
    BagSlot,
    BankTab,
    BuildLibrarySlot,
    BuildLoadoutTab,
    Champion,
    CollectibleCapacity,
    Content,
    CraftingRecipe,
    Dye,
    GearLoadoutTab,
    GliderSkin,
    JadeBotSkin,
    /// Homestead conjured doorway skins (e.g. 105144). Not on the wiki as of 2026-09-27.
    MagicDoorSkin,
    Minipet,
    /// Mount skins.
    Ms,
    Outfit,
    /// Spelled this way on the wiki, which doubts it exists; no item uses it as of 2026-09-27.
    RandomUlock,
    SharedSlot,
    /// Fashion Template Expansion (106996). Not on the wiki as of 2026-09-27.
    WardrobeTemplateTab,
}

// ── Container ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerDetails {
    #[serde(rename = "type")]
    pub container_type: ContainerType,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ContainerType {
    Default,
    GiftBox,
    Immediate,
    OpenUI,
}

// ── Gathering ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatheringDetails {
    #[serde(rename = "type")]
    pub gathering_type: GatheringType,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GatheringType {
    Bait,
    Fishing,
    Foraging,
    Logging,
    Lure,
    Mining,
}

// ── Gizmo ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GizmoDetails {
    #[serde(rename = "type")]
    pub gizmo_type: GizmoType,
    #[serde(default)]
    pub guild_upgrade_id: Option<GuildUpgradeId>,
    #[serde(default)]
    /// Undocumented; ids of the vendor NPCs the gizmo opens. No API endpoint resolves them.
    pub vendor_ids: Vec<u32>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GizmoType {
    ContainerKey,
    Default,
    RentableContractNpc,
    UnlimitedConsumable,
}

// ── Miniature ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiniPetDetails {
    pub minipet_id: crate::endpoints::minis::MiniId,
}

// ── Tool (Salvage kit) ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDetails {
    /// Always `"Salvage"`.
    #[serde(rename = "type")]
    pub tool_type: ToolType,
    pub charges: u32,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ToolType {
    Salvage,
}

// ── Trinket ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrinketDetails {
    #[serde(rename = "type")]
    pub trinket_type: TrinketType,
    #[serde(default)]
    pub infusion_slots: Vec<InfusionSlot>,
    #[serde(default)]
    pub attribute_adjustment: f64,
    #[serde(default)]
    pub infix_upgrade: Option<InfixUpgrade>,
    #[serde(default)]
    pub suffix_item_id: Option<ItemId>,
    /// Second upgrade slot (two-handed weapons). Absent, `""` on older schemas, or an item id.
    #[serde(default, deserialize_with = "item_id_or_empty")]
    pub secondary_suffix_item_id: Option<ItemId>,
    #[serde(default)]
    pub stat_choices: Vec<ItemStatId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TrinketType {
    Accessory,
    Amulet,
    Ring,
}

// ── Upgrade component ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeComponentDetails {
    /// Undocumented; sent on every upgrade component, always 0 as of 2026-09-27.
    #[serde(default)]
    pub attribute_adjustment: f64,
    #[serde(rename = "type")]
    pub upgrade_type: UpgradeComponentType,
    #[serde(default)]
    pub flags: Vec<UpgradeComponentFlag>,
    #[serde(default)]
    pub infusion_upgrade_flags: Vec<InfusionUpgradeFlag>,
    pub suffix: String,
    pub infix_upgrade: InfixUpgrade,
    #[serde(default)]
    pub bonuses: Vec<String>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpgradeComponentType {
    Default,
    Gem,
    Rune,
    Sigil,
}

/// Which item slots accept this upgrade component.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpgradeComponentFlag {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
    Harpoon,
    HeavyArmor,
    LightArmor,
    LongBow,
    Mace,
    MediumArmor,
    Pistol,
    Rifle,
    Scepter,
    Shield,
    ShortBow,
    Speargun,
    Staff,
    Sword,
    Torch,
    Trinket,
    Trident,
    Warhorn,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InfusionUpgradeFlag {
    Enrichment,
    Infusion,
}

// ── Weapon ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponDetails {
    #[serde(rename = "type")]
    pub weapon_type: WeaponType,
    pub damage_type: DamageType,
    pub min_power: u32,
    pub max_power: u32,
    pub defense: u32,
    #[serde(default)]
    pub infusion_slots: Vec<InfusionSlot>,
    #[serde(default)]
    pub attribute_adjustment: f64,
    #[serde(default)]
    pub infix_upgrade: Option<InfixUpgrade>,
    #[serde(default)]
    pub suffix_item_id: Option<ItemId>,
    /// Second upgrade slot (two-handed weapons). Absent, `""` on older schemas, or an item id.
    #[serde(default, deserialize_with = "item_id_or_empty")]
    pub secondary_suffix_item_id: Option<ItemId>,
    #[serde(default)]
    pub stat_choices: Vec<ItemStatId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WeaponType {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
    Harpoon,
    LargeBundle,
    LongBow,
    Mace,
    Pistol,
    Rifle,
    Scepter,
    Shield,
    ShortBow,
    SmallBundle,
    Speargun,
    Staff,
    Sword,
    Torch,
    Toy,
    ToyTwoHanded,
    Trident,
    Warhorn,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DamageType {
    Choking,
    Fire,
    Ice,
    Lightning,
    Physical,
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::ItemFlag;

    #[test]
    fn unknown_item_flag_deserializes_to_unknown() {
        let flags: Vec<ItemFlag> =
            serde_json::from_str(r#"["AccountBound","BrandNewFlagFromAnet"]"#).unwrap();
        assert_eq!(flags[0], ItemFlag::AccountBound);
        assert_eq!(
            flags[1],
            ItemFlag::Unknown("BrandNewFlagFromAnet".to_string())
        );
    }

    #[test]
    fn unknown_item_flag_serializes_raw_string() {
        let flag = ItemFlag::Unknown("FutureFlag".to_string());
        assert_eq!(serde_json::to_string(&flag).unwrap(), r#""FutureFlag""#);
    }

    // Details JSON is the `details` sub-object from the GW2 API.
    // The `"type"` field within details is the sub-type discriminator.

    fn details_of(item_type: ItemType, json: &str) -> ItemDetails {
        ItemDetails::for_item_type(&item_type, serde_json::from_str(json).unwrap()).unwrap()
    }

    #[test]
    fn details_of_an_unmodelled_item_type_are_kept_raw_and_reported() {
        let (details, ignored) =
            crate::ignored::collect(|| details_of(ItemType::Trophy, r#"{"type":"Default"}"#));
        assert!(matches!(details, ItemDetails::Unknown(_)), "{details:?}");
        assert_eq!(ignored, ["ItemDetails::Trophy"]);
    }

    #[test]
    fn armor_details_deserializes() {
        let json = r#"{"type":"Coat","weight_class":"Heavy","defense":300,"infusion_slots":[],"attribute_adjustment":0.0,"secondary_suffix_item_id":""}"#;
        let details = details_of(ItemType::Armor, json);
        match details {
            ItemDetails::Armor(a) => {
                assert_eq!(a.armor_type, ArmorType::Coat);
                assert_eq!(a.weight_class, WeightClass::Heavy);
            }
            other => panic!("expected Armor, got {:?}", other),
        }
    }

    #[test]
    fn weapon_details_deserializes() {
        // The details object "type" is the weapon slot (e.g. "LongBow").
        let json = r#"{
            "type": "LongBow",
            "damage_type": "Physical",
            "min_power": 385,
            "max_power": 452,
            "defense": 0,
            "infusion_slots": [],
            "infix_upgrade": {
                "attributes": [
                    { "attribute": "Power", "modifier": 62 },
                    { "attribute": "Precision", "modifier": 44 }
                ]
            },
            "suffix_item_id": 24547,
            "secondary_suffix_item_id": ""
        }"#;
        let details = details_of(ItemType::Weapon, json);
        match details {
            ItemDetails::Weapon(w) => {
                assert_eq!(w.weapon_type, WeaponType::LongBow);
                assert_eq!(w.damage_type, DamageType::Physical);
                assert_eq!(w.min_power, 385);
            }
            other => panic!("expected Weapon, got {:?}", other),
        }
    }

    #[test]
    fn consumable_food_deserializes() {
        // The details object "type" is the consumable sub-type.
        let json = r#"{
            "type": "Food",
            "duration_ms": 1800000,
            "apply_count": 1,
            "name": "Nourishment",
            "icon": "https://render.guildwars2.com/file/foo/bar.png",
            "description": "30% Magic Find"
        }"#;
        let details = details_of(ItemType::Consumable, json);
        match details {
            ItemDetails::Consumable(c) => {
                assert_eq!(c.consumable_type, ConsumableType::Food);
                assert_eq!(c.duration_ms, Some(1800000));
            }
            other => panic!("expected Consumable, got {:?}", other),
        }
    }

    #[test]
    fn bag_details_deserializes() {
        let json = r#"{"size":20,"no_sell_or_sort":false}"#;
        let details = details_of(ItemType::Bag, json);
        match details {
            ItemDetails::Bag(b) => assert_eq!(b.size, 20),
            other => panic!("expected Bag, got {:?}", other),
        }
    }

    #[test]
    fn trinket_details_deserializes() {
        let json = r#"{"type":"Ring","infusion_slots":[],"attribute_adjustment":0.0,"secondary_suffix_item_id":""}"#;
        let details = details_of(ItemType::Trinket, json);
        match details {
            ItemDetails::Trinket(t) => assert_eq!(t.trinket_type, TrinketType::Ring),
            other => panic!("expected Trinket, got {:?}", other),
        }
    }

    #[test]
    fn upgrade_component_deserializes() {
        let json = r#"{"type":"Sigil","flags":["Axe","Sword"],"infusion_upgrade_flags":[],"suffix":"of Fire","infix_upgrade":{"attributes":[]}}"#;
        let details = details_of(ItemType::UpgradeComponent, json);
        match details {
            ItemDetails::UpgradeComponent(u) => {
                assert_eq!(u.upgrade_type, UpgradeComponentType::Sigil);
                assert_eq!(u.suffix, "of Fire");
            }
            other => panic!("expected UpgradeComponent, got {:?}", other),
        }
    }

    #[test]
    fn container_details_deserializes() {
        let json = r#"{"type":"GiftBox"}"#;
        let details = details_of(ItemType::Container, json);
        assert!(matches!(details, ItemDetails::Container(_)));
    }

    #[test]
    fn gathering_details_deserializes() {
        let json = r#"{"type":"Mining"}"#;
        let details = details_of(ItemType::Gathering, json);
        assert!(matches!(details, ItemDetails::Gathering(_)));
    }

    #[test]
    fn tool_details_deserializes() {
        let json = r#"{"type":"Salvage","charges":25}"#;
        let details = details_of(ItemType::Tool, json);
        match details {
            ItemDetails::Tool(t) => assert_eq!(t.charges, 25),
            other => panic!("expected Tool, got {:?}", other),
        }
    }

    fn item_json(item_type: &str, details: &str) -> String {
        format!(
            r#"{{"id":1,"chat_link":"[&AgEBAAAA]","name":"x","type":"{item_type}","rarity":"Fine","level":0,"vendor_value":0,"details":{details}}}"#
        )
    }

    #[test]
    fn immediate_consumable_is_not_a_container() {
        let json = item_json(
            "Consumable",
            r#"{"type":"Immediate","description":"Grants a buff","duration_ms":1000}"#,
        );
        let item: Item = serde_json::from_str(&json).unwrap();
        match item.details {
            Some(ItemDetails::Consumable(c)) => assert_eq!(c.duration_ms, Some(1000)),
            other => panic!("expected Consumable, got {other:?}"),
        }
    }

    #[test]
    fn default_container_is_not_a_gizmo() {
        let item: Item =
            serde_json::from_str(&item_json("Container", r#"{"type":"Default"}"#)).unwrap();
        assert!(
            matches!(item.details, Some(ItemDetails::Container(_))),
            "{:?}",
            item.details
        );

        let item: Item = serde_json::from_str(&item_json(
            "Gizmo",
            r#"{"type":"Default","vendor_ids":[1]}"#,
        ))
        .unwrap();
        assert!(
            matches!(item.details, Some(ItemDetails::Gizmo(_))),
            "{:?}",
            item.details
        );
    }

    #[test]
    fn item_round_trips_through_serialize() {
        let item: Item =
            serde_json::from_str(&item_json("Container", r#"{"type":"Default"}"#)).unwrap();
        let back: Item = serde_json::from_value(serde_json::to_value(&item).unwrap()).unwrap();
        assert_eq!(back.id, item.id);
        assert!(matches!(back.details, Some(ItemDetails::Container(_))));
    }

    #[test]
    fn secondary_suffix_is_an_item_id_or_empty() {
        let two_sigils = r#"{"type":"LongBow","damage_type":"Physical","min_power":920,"max_power":1080,"defense":0,"infusion_slots":[],"attribute_adjustment":682.88,"suffix_item_id":24615,"secondary_suffix_item_id":24599}"#;
        match details_of(ItemType::Weapon, two_sigils) {
            ItemDetails::Weapon(w) => {
                assert_eq!(w.secondary_suffix_item_id.map(|i| i.0), Some(24599))
            }
            other => panic!("expected Weapon, got {other:?}"),
        }
        let empty = r#"{"type":"Ring","infusion_slots":[],"attribute_adjustment":0.0,"secondary_suffix_item_id":""}"#;
        match details_of(ItemType::Trinket, empty) {
            ItemDetails::Trinket(t) => assert!(t.secondary_suffix_item_id.is_none()),
            other => panic!("expected Trinket, got {other:?}"),
        }
    }
}
