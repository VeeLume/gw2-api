//! `/v2/characters` and `/v2/characters/:id/*` — the account's characters.
//!
//! The id of a character is its name. The sub-resources are methods on the
//! handle that take the name: `client.characters().core("Name")`.
//!
//! Not modelled: `/v2/characters/:id/skills` and `/specializations`. They predate
//! build tabs and answer 404 at schema 2019-12-19 and later (build tabs replaced them).

use chrono::{DateTime, Utc};
use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::client::auth::Authenticated;
use crate::client::{Gw2Client, segment};
use crate::common::{CraftingDiscipline, Profession};
use crate::endpoints::account::{BankSlot, Binding, SelectedStats};
use crate::endpoints::backstory::BackstoryAnswerId;
use crate::endpoints::colors::ColorId;
use crate::endpoints::guild::GuildId;
use crate::endpoints::items::ItemId;
use crate::endpoints::legends::LegendId;
use crate::endpoints::pets::PetId;
use crate::endpoints::pvp::PvpAmuletId;
use crate::endpoints::races::RaceId;
use crate::endpoints::recipes::RecipeId;
use crate::endpoints::skills::SkillId;
use crate::endpoints::skins::SkinId;
use crate::endpoints::specializations::SpecializationId;
use crate::endpoints::stories::QuestId;
use crate::endpoints::titles::TitleId;
use crate::endpoints::traits::TraitId;
use crate::endpoints::wvw::WvwAbilityId;
use crate::error::Gw2ApiError;

// ── Character ─────────────────────────────────────────────────────────────────

/// A character, with everything the sub-resources return.
#[gw2_endpoint(path = "characters", id_type = String, auth, paged, id_field = name)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: CharacterId,
    pub race: RaceId,
    pub gender: Gender,
    pub profession: Profession,
    pub level: u32,
    /// The represented guild.
    #[serde(default)]
    pub guild: Option<GuildId>,
    /// Seconds played.
    pub age: u64,
    pub created: DateTime<Utc>,
    #[serde(default)]
    pub last_modified: Option<DateTime<Utc>>,
    pub deaths: u32,
    /// The selected title.
    #[serde(default)]
    pub title: Option<TitleId>,
    #[serde(default)]
    pub flags: Vec<CharacterFlag>,
    pub backstory: Vec<BackstoryAnswerId>,
    pub crafting: Vec<CraftingEntry>,
    pub recipes: Vec<RecipeId>,
    pub training: Vec<TrainingProgress>,
    pub wvw_abilities: Vec<WvwAbilityRank>,
    pub bags: Vec<Option<Bag>>,
    /// Equipped items and the equipment in the armory, with the tabs they belong to.
    pub equipment: Vec<EquipmentItem>,
    pub equipment_tabs: Vec<EquipmentTab>,
    pub equipment_tabs_unlocked: u32,
    pub active_equipment_tab: u32,
    pub build_tabs: Vec<BuildTab>,
    pub build_tabs_unlocked: u32,
    pub active_build_tab: u32,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Gender {
    Male,
    Female,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CharacterFlag {
    Beta,
}

/// A crafting discipline of the character.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftingEntry {
    pub discipline: CraftingDiscipline,
    pub rating: u32,
    /// Whether the discipline is one of the two active ones.
    pub active: bool,
}

/// Hero point spending in one training track (`/v2/professions` `training`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingProgress {
    pub id: u32,
    pub spent: u32,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwAbilityRank {
    pub id: WvwAbilityId,
    pub rank: u32,
}

/// An equipped bag. Its slots use the same shape as bank slots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bag {
    /// The bag item.
    pub id: ItemId,
    pub size: u32,
    /// Empty slots are `None`.
    pub inventory: Vec<Option<BankSlot>>,
}

// ── Equipment ─────────────────────────────────────────────────────────────────

/// An item equipped or stored in the equipment armory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentItem {
    pub id: ItemId,
    /// Missing for items that are only in the armory.
    #[serde(default)]
    pub slot: Option<EquipmentSlot>,
    #[serde(default)]
    pub location: Option<EquipmentLocation>,
    /// The equipment tabs the item is in.
    #[serde(default)]
    pub tabs: Vec<u32>,
    /// For legendary armory items: how many copies are in use.
    #[serde(default)]
    pub count: Option<u32>,
    #[serde(default)]
    pub charges: Option<u32>,
    #[serde(default)]
    pub skin: Option<SkinId>,
    /// Dyes per channel; `None` for an undyed channel.
    #[serde(default)]
    pub dyes: Vec<Option<ColorId>>,
    #[serde(default)]
    pub upgrades: Vec<ItemId>,
    #[serde(default)]
    pub infusions: Vec<ItemId>,
    #[serde(default)]
    pub stats: Option<SelectedStats>,
    #[serde(default)]
    pub binding: Option<Binding>,
    #[serde(default)]
    pub bound_to: Option<CharacterId>,
}

/// Equipment slot. `Relic` is not on the wiki as of 2026-09-27.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EquipmentSlot {
    HelmAquatic,
    Backpack,
    Coat,
    Boots,
    Gloves,
    Helm,
    Leggings,
    Shoulders,
    Accessory1,
    Accessory2,
    Ring1,
    Ring2,
    Amulet,
    Relic,
    WeaponAquaticA,
    WeaponAquaticB,
    WeaponA1,
    WeaponA2,
    WeaponB1,
    WeaponB2,
    Sickle,
    Axe,
    Pick,
    PowerCore,
    FishingLure,
    FishingBait,
    FishingRod,
    SensoryArray,
    ServiceChip,
}

/// Where an equipment item is.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EquipmentLocation {
    Equipped,
    /// In an equipment tab, not the active one.
    Armory,
    EquippedFromLegendaryArmory,
    LegendaryArmory,
}

/// An equipment tab (armory template).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentTab {
    pub tab: u32,
    pub name: String,
    pub is_active: bool,
    pub equipment: Vec<EquipmentItem>,
    pub equipment_pvp: PvpEquipment,
}

/// PvP equipment of a tab. Unselected entries are `None`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpEquipment {
    #[serde(default)]
    pub amulet: Option<PvpAmuletId>,
    #[serde(default)]
    pub rune: Option<ItemId>,
    #[serde(default)]
    pub sigils: Vec<Option<ItemId>>,
}

// ── Builds ────────────────────────────────────────────────────────────────────

/// A build tab (build template).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildTab {
    pub tab: u32,
    pub is_active: bool,
    pub build: CharacterBuild,
}

/// A build: specializations, skills and profession extras. Unselected entries are `None`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterBuild {
    pub name: String,
    pub profession: Profession,
    pub specializations: Vec<BuildSpecialization>,
    pub skills: BuildSkills,
    pub aquatic_skills: BuildSkills,
    /// Revenant only.
    #[serde(default)]
    pub legends: Option<Vec<Option<LegendId>>>,
    /// Revenant only.
    #[serde(default)]
    pub aquatic_legends: Option<Vec<Option<LegendId>>>,
    /// Ranger only.
    #[serde(default)]
    pub pets: Option<BuildPets>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSpecialization {
    #[serde(default)]
    pub id: Option<SpecializationId>,
    pub traits: Vec<Option<TraitId>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSkills {
    #[serde(default)]
    pub heal: Option<SkillId>,
    pub utilities: Vec<Option<SkillId>>,
    #[serde(default)]
    pub elite: Option<SkillId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildPets {
    pub terrestrial: Vec<Option<PetId>>,
    pub aquatic: Vec<Option<PetId>>,
}

// ── Sub-resource shapes ───────────────────────────────────────────────────────

/// `/v2/characters/:id/core`: the character without its lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterCore {
    pub name: CharacterId,
    pub race: RaceId,
    pub gender: Gender,
    pub profession: Profession,
    pub level: u32,
    #[serde(default)]
    pub guild: Option<GuildId>,
    pub age: u64,
    pub created: DateTime<Utc>,
    #[serde(default)]
    pub last_modified: Option<DateTime<Utc>>,
    pub deaths: u32,
    #[serde(default)]
    pub title: Option<TitleId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterBackstory {
    pub backstory: Vec<BackstoryAnswerId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterCrafting {
    pub crafting: Vec<CraftingEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterEquipment {
    pub equipment: Vec<EquipmentItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterInventory {
    pub bags: Vec<Option<Bag>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterRecipes {
    pub recipes: Vec<RecipeId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterTraining {
    pub training: Vec<TrainingProgress>,
}

/// `/v2/characters/:id/sab`: Super Adventure Box progress.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSab {
    pub zones: Vec<SabZone>,
    pub unlocks: Vec<SabUnlock>,
    pub songs: Vec<SabSong>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SabZone {
    /// Unique per world, zone and mode.
    pub id: u32,
    pub mode: SabMode,
    pub world: u32,
    pub zone: u32,
}

#[gw2_enum(lowercase)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SabMode {
    Infantile,
    Normal,
    Tribulation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SabUnlock {
    pub id: u32,
    /// Unlocalized, e.g. `"whip"`.
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SabSong {
    pub id: u32,
    #[serde(default)]
    pub name: Option<String>,
}

// ── Sub-resource methods ──────────────────────────────────────────────────────

fn sub_path(name: &CharacterId, part: &str) -> Result<String, Gw2ApiError> {
    Ok(format!("/characters/{}/{part}", segment(&name.0)?))
}

/// The first character of the account, for the registry smoke tests.
#[doc(hidden)]
pub async fn first_character(client: &Gw2Client<Authenticated>) -> Result<CharacterId, String> {
    let ids = client
        .characters()
        .list_ids()
        .await
        .map_err(|e| e.to_string())?;
    ids.into_iter()
        .next()
        .ok_or_else(|| "the account has no characters".to_string())
}

/// Name, race, level, guild, age, deaths and title.
#[gw2_endpoint(path = "characters/:id/core", auth, test_params(name = first_character(&client).await?))]
pub async fn core(&self, name: impl Into<CharacterId>) -> Result<CharacterCore, Gw2ApiError> {
    self.0.request(sub_path(&name.into(), "core")?).send().await
}

/// Backstory answers chosen at character creation.
#[gw2_endpoint(path = "characters/:id/backstory", auth, test_params(name = first_character(&client).await?))]
pub async fn backstory(
    &self,
    name: impl Into<CharacterId>,
) -> Result<CharacterBackstory, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "backstory")?)
        .send()
        .await
}

/// Crafting disciplines and ratings.
#[gw2_endpoint(path = "characters/:id/crafting", auth, test_params(name = first_character(&client).await?))]
pub async fn crafting(
    &self,
    name: impl Into<CharacterId>,
) -> Result<CharacterCrafting, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "crafting")?)
        .send()
        .await
}

/// Equipped items and the equipment armory.
#[gw2_endpoint(path = "characters/:id/equipment", auth, test_params(name = first_character(&client).await?))]
pub async fn equipment(
    &self,
    name: impl Into<CharacterId>,
) -> Result<CharacterEquipment, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "equipment")?)
        .send()
        .await
}

/// Bags and their contents.
#[gw2_endpoint(path = "characters/:id/inventory", auth, test_params(name = first_character(&client).await?))]
pub async fn inventory(
    &self,
    name: impl Into<CharacterId>,
) -> Result<CharacterInventory, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "inventory")?)
        .send()
        .await
}

/// Recipes the character has learned.
#[gw2_endpoint(path = "characters/:id/recipes", auth, test_params(name = first_character(&client).await?))]
pub async fn recipes(&self, name: impl Into<CharacterId>) -> Result<CharacterRecipes, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "recipes")?)
        .send()
        .await
}

/// Hero point spending per training track.
#[gw2_endpoint(path = "characters/:id/training", auth, test_params(name = first_character(&client).await?))]
pub async fn training(
    &self,
    name: impl Into<CharacterId>,
) -> Result<CharacterTraining, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "training")?)
        .send()
        .await
}

/// Super Adventure Box progress.
#[gw2_endpoint(path = "characters/:id/sab", auth, test_params(name = first_character(&client).await?))]
pub async fn sab(&self, name: impl Into<CharacterId>) -> Result<CharacterSab, Gw2ApiError> {
    self.0.request(sub_path(&name.into(), "sab")?).send().await
}

/// Ids of the hero challenges the character has completed.
#[gw2_endpoint(path = "characters/:id/heropoints", auth, test_params(name = first_character(&client).await?))]
pub async fn heropoints(&self, name: impl Into<CharacterId>) -> Result<Vec<String>, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "heropoints")?)
        .send()
        .await
}

/// Story quests the character has completed.
#[gw2_endpoint(path = "characters/:id/quests", auth, test_params(name = first_character(&client).await?))]
pub async fn quests(&self, name: impl Into<CharacterId>) -> Result<Vec<QuestId>, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "quests")?)
        .send()
        .await
}

/// All build tabs.
#[gw2_endpoint(path = "characters/:id/buildtabs", auth, test_params(name = first_character(&client).await?))]
pub async fn buildtabs(&self, name: impl Into<CharacterId>) -> Result<Vec<BuildTab>, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "buildtabs")?)
        .param("tabs", "all")
        .send()
        .await
}

/// The active build tab.
#[gw2_endpoint(
    path = "characters/:id/buildtabs/active",
    auth,
    parent = CharactersEndpoint,
    test_params(name = first_character(&client).await?)
)]
pub async fn active_buildtab(&self, name: impl Into<CharacterId>) -> Result<BuildTab, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "buildtabs/active")?)
        .send()
        .await
}

/// All equipment tabs.
#[gw2_endpoint(path = "characters/:id/equipmenttabs", auth, test_params(name = first_character(&client).await?))]
pub async fn equipmenttabs(
    &self,
    name: impl Into<CharacterId>,
) -> Result<Vec<EquipmentTab>, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "equipmenttabs")?)
        .param("tabs", "all")
        .send()
        .await
}

/// The active equipment tab.
#[gw2_endpoint(
    path = "characters/:id/equipmenttabs/active",
    auth,
    parent = CharactersEndpoint,
    test_params(name = first_character(&client).await?)
)]
pub async fn active_equipmenttab(
    &self,
    name: impl Into<CharacterId>,
) -> Result<EquipmentTab, Gw2ApiError> {
    self.0
        .request(sub_path(&name.into(), "equipmenttabs/active")?)
        .send()
        .await
}
