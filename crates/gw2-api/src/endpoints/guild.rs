//! `/v2/guild/*` — permissions, upgrades, guild search, and a guild's details, log,
//! members, ranks, vault, storage, teams, treasury and built upgrades.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use gw2_api_macros::{gw2_endpoint, gw2_enum, gw2_tagged_union};
use serde::{Deserialize, Serialize};

use crate::client::auth::Authenticated;
use crate::client::{Gw2Client, segment};
use crate::coin::Coin;
use crate::endpoints::colors::ColorId;
use crate::endpoints::emblem::{EmblemBackgroundId, EmblemForegroundId};
use crate::endpoints::items::ItemId;
use crate::endpoints::maps::MapId;
use crate::endpoints::pvp::{
    PvpGameId, PvpGameResult, PvpRatingType, PvpScores, PvpSeasonId, PvpTeam, PvpWinLoss,
};
use crate::endpoints::recipes::RecipeId;
use crate::error::{Gw2ApiError, MEMBERSHIP_REQUIRED};

/// A guild id (a GUID).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GuildId(pub String);

impl std::fmt::Display for GuildId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Handle for `/v2/guild/*`. Access via `client.guild()`. (`/v2/guild` itself is a 404.)
#[gw2_endpoint(path = "guild", namespace, no_registry)]
pub struct Guild;

/// A guild rank permission (e.g. `ClaimableEditOptions`).
#[gw2_endpoint(path = "guild/permissions", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildPermission {
    pub id: GuildPermissionId,
    pub name: String,
    pub description: String,
}

/// A guild hall upgrade, decoration or consumable.
#[gw2_endpoint(path = "guild/upgrades", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildUpgrade {
    pub id: GuildUpgradeId,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub upgrade_type: GuildUpgradeType,
    pub icon: String,
    /// Build time (0 for instant).
    pub build_time: u32,
    /// Guild level needed.
    pub required_level: u32,
    /// Guild experience awarded when built.
    pub experience: u32,
    pub prerequisites: Vec<GuildUpgradeId>,
    pub costs: Vec<GuildUpgradeCost>,
    /// `BankBag` only: item slots of the guild bank tab.
    #[serde(default)]
    pub bag_max_items: Option<u32>,
    /// `BankBag` only: coin capacity of the guild bank tab.
    #[serde(default)]
    pub bag_max_coins: Option<Coin>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GuildUpgradeType {
    /// Mine capacity upgrades.
    AccumulatingCurrency,
    /// Guild bank tabs.
    BankBag,
    /// Permanent guild buffs.
    Boost,
    /// Guild WvW tactics.
    Claimable,
    /// Banners and guild siege.
    Consumable,
    /// Scribe-crafted decorations.
    Decoration,
    GuildHall,
    GuildHallExpedition,
    Hub,
    Queue,
    /// Permanent unlocks such as merchants.
    Unlock,
}

/// One cost of a guild upgrade. Serializes with a `"type"` field, like the API.
#[gw2_tagged_union]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum GuildUpgradeCost {
    Item {
        name: String,
        count: u32,
        item_id: ItemId,
    },
    /// Guild-bound collectibles such as Guild Favor.
    Collectible {
        name: String,
        count: u32,
        item_id: ItemId,
    },
    /// Guild currencies such as Aetherium; the API gives only the name.
    Currency {
        name: String,
        count: u32,
    },
    Coins {
        count: Coin,
    },
    Unknown {
        type_: String,
    },
}

// ── A guild: /v2/guild/:id and its sub-resources ──────────────────────────────
//
// `guild` is the namespace for permissions and upgrades, so a guild and its
// parts are methods that take the id: `client.guild().get(id)`, `.log(id)`, …
// Everything except `get` and `search` needs a key of a guild leader (members,
// ranks and teams also work for members with the right rank permissions).

/// A guild. Without a key of a member only `id`, `name`, `tag` and `emblem` are sent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildInfo {
    pub id: GuildId,
    pub name: String,
    pub tag: String,
    #[serde(default)]
    pub emblem: Option<GuildEmblem>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub motd: Option<String>,
    #[serde(default)]
    pub influence: Option<u32>,
    /// A number; the wiki calls it a string.
    #[serde(default)]
    pub aetherium: Option<u32>,
    #[serde(default)]
    pub favor: Option<u32>,
    #[serde(default)]
    pub resonance: Option<u32>,
    #[serde(default)]
    pub member_count: Option<u32>,
    #[serde(default)]
    pub member_capacity: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildEmblem {
    pub background: GuildEmblemBackground,
    pub foreground: GuildEmblemForeground,
    #[serde(default)]
    pub flags: Vec<GuildEmblemFlag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildEmblemBackground {
    pub id: EmblemBackgroundId,
    pub colors: Vec<ColorId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildEmblemForeground {
    pub id: EmblemForegroundId,
    pub colors: Vec<ColorId>,
}

/// The wiki lists only the background flips; foreground flips occur live.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GuildEmblemFlag {
    FlipBackgroundHorizontal,
    FlipBackgroundVertical,
    FlipForegroundHorizontal,
    FlipForegroundVertical,
}

/// One entry of the guild log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildLogEntry {
    /// Unique within the guild only.
    pub id: u32,
    pub time: DateTime<Utc>,
    /// The account that caused the entry; missing on some (e.g. queued upgrades).
    #[serde(default)]
    pub user: Option<String>,
    #[serde(flatten)]
    pub kind: GuildLogKind,
}

/// The type-specific part of a [`GuildLogEntry`]. Serializes with a `"type"` field.
#[gw2_tagged_union]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GuildLogKind {
    Joined {},
    Invited {
        invited_by: String,
    },
    /// `declined_by` is missing when the invited account declined.
    InviteDeclined {
        declined_by: Option<String>,
    },
    Kick {
        kicked_by: String,
    },
    /// `changed_by` is missing on some entries.
    RankChange {
        changed_by: Option<String>,
        old_rank: String,
        new_rank: String,
    },
    Treasury {
        item_id: ItemId,
        count: u32,
    },
    Stash {
        operation: StashOperation,
        item_id: ItemId,
        count: u32,
        coins: Coin,
    },
    Motd {
        motd: String,
    },
    Upgrade {
        action: UpgradeAction,
        upgrade_id: GuildUpgradeId,
        /// With `completed`: how many were added.
        count: Option<u32>,
        /// When built by consuming an item (e.g. a decoration).
        item_id: Option<ItemId>,
        /// When crafted at a scribe station.
        recipe_id: Option<RecipeId>,
    },
    /// The wiki swaps the two: `participants` holds the account names.
    Influence {
        activity: InfluenceActivity,
        participants: Vec<String>,
        total_participants: u32,
    },
    Mission {
        state: MissionState,
        influence: u32,
    },
    Unknown {
        type_: String,
    },
}

#[gw2_enum(lowercase)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StashOperation {
    Deposit,
    Withdraw,
    Move,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpgradeAction {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "sped_up")]
    SpedUp,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InfluenceActivity {
    #[serde(rename = "daily_login")]
    DailyLogin,
    #[serde(rename = "gifted")]
    Gifted,
}

#[gw2_enum(lowercase)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MissionState {
    Start,
    Success,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildMember {
    /// Account name.
    pub name: String,
    /// A [`GuildRank`] id.
    pub rank: String,
    /// Missing for members who joined before joins were tracked.
    #[serde(default)]
    pub joined: Option<DateTime<Utc>>,
    /// Whether the member picked this guild for WvW matchmaking.
    pub wvw_member: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildRank {
    /// The rank name.
    pub id: String,
    pub order: u32,
    pub permissions: Vec<GuildPermissionId>,
    pub icon: String,
}

/// One section of the guild vault.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildStashSection {
    /// The upgrade that unlocked the section.
    pub upgrade_id: GuildUpgradeId,
    pub size: u32,
    pub coins: Coin,
    #[serde(default)]
    pub note: Option<String>,
    /// Exactly `size` slots; empty slots are `None`.
    pub inventory: Vec<Option<GuildStashSlot>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildStashSlot {
    pub id: ItemId,
    pub count: u32,
}

/// Decorations and other upgrades in the guild storage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildStorageEntry {
    pub id: GuildUpgradeId,
    pub count: u32,
}

/// An item in the guild treasury, and the queued upgrades that need it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildTreasuryEntry {
    pub item_id: ItemId,
    pub count: u32,
    pub needed_by: Vec<GuildTreasuryNeed>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildTreasuryNeed {
    pub upgrade_id: GuildUpgradeId,
    pub count: u32,
}

/// A guild PvP team.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildTeam {
    /// Unique within the guild only.
    pub id: u32,
    pub name: String,
    pub state: GuildTeamState,
    pub members: Vec<GuildTeamMember>,
    pub aggregate: PvpWinLoss,
    pub ladders: HashMap<String, PvpWinLoss>,
    pub games: Vec<GuildTeamGame>,
    #[serde(default)]
    pub seasons: Vec<GuildTeamSeason>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GuildTeamState {
    Active,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildTeamMember {
    pub name: String,
    pub role: GuildTeamRole,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GuildTeamRole {
    Captain,
    Member,
}

/// A team game: like [`PvpGame`](crate::endpoints::pvp::PvpGame) without the profession.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildTeamGame {
    pub id: PvpGameId,
    pub map_id: MapId,
    pub started: DateTime<Utc>,
    pub ended: DateTime<Utc>,
    pub result: PvpGameResult,
    pub team: PvpTeam,
    pub scores: PvpScores,
    pub rating_type: PvpRatingType,
    /// Missing on team games, though the wiki says they match `/v2/pvp/games`.
    #[serde(default)]
    pub rating_change: Option<i32>,
    #[serde(default)]
    pub season: Option<PvpSeasonId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildTeamSeason {
    pub id: PvpSeasonId,
    pub wins: u32,
    pub losses: u32,
    pub rating: u32,
}

/// The first guild the key's account leads, for the registry smoke tests.
#[doc(hidden)]
pub async fn led_guild(client: &Gw2Client<Authenticated>) -> Result<GuildId, String> {
    let account = client.account().get().await.map_err(|e| e.to_string())?;
    account
        .guild_leader
        .and_then(|g| g.into_iter().next())
        .ok_or_else(|| "the account leads no guild (or the key lacks the guilds scope)".to_string())
}

/// The ArenaNet guild, a public id for the smoke test of [`get`](GuildEndpoint::get).
#[doc(hidden)]
pub const SAMPLE_GUILD: &str = "4BBB52AA-D768-4FC6-8EDE-C299F2822F0F";

/// `/guild/{id}` plus `suffix` (empty, or starting with `/`), with the id encoded.
fn guild_path(id: &GuildId, suffix: &str) -> Result<String, Gw2ApiError> {
    Ok(format!("/guild/{}{suffix}", segment(id)?))
}

/// A guild's public details (id, name, tag, emblem); everything with a key of a
/// member, who need not be the leader.
///
/// With a key of an account outside the guild the API answers 403 `"membership
/// required"` instead of the public view, so this asks again without the key.
#[gw2_endpoint(path = "guild/:id", test_params(id = GuildId(SAMPLE_GUILD.to_string())))]
pub async fn get(&self, id: GuildId) -> Result<GuildInfo, Gw2ApiError> {
    let path = guild_path(&id, "")?;
    match self.0.request(path.clone()).send().await {
        Err(Gw2ApiError::AccessDenied(text)) if text == MEMBERSHIP_REQUIRED && self.0.has_key() => {
            self.0.without_key().request(path).send().await
        }
        result => result,
    }
}

/// Ids of the guilds with exactly this name.
#[gw2_endpoint(path = "guild/search", test_params(name = "ArenaNet"))]
pub async fn search(&self, name: &str) -> Result<Vec<GuildId>, Gw2ApiError> {
    self.0
        .request("/guild/search")
        .param("name", name)
        .send()
        .await
}

/// The guild log (the last 100 entries per type), newest first. With `since`, only
/// entries after that log id.
#[gw2_endpoint(path = "guild/:id/log", auth, test_params(id = led_guild(&client).await?, since = None))]
pub async fn log(
    &self,
    id: GuildId,
    since: Option<u32>,
) -> Result<Vec<GuildLogEntry>, Gw2ApiError> {
    let mut req = self.0.request(guild_path(&id, "/log")?);
    if let Some(since) = since {
        req = req.param("since", since);
    }
    req.send().await
}

#[gw2_endpoint(path = "guild/:id/members", auth, test_params(id = led_guild(&client).await?))]
pub async fn members(&self, id: GuildId) -> Result<Vec<GuildMember>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/members")?).send().await
}

#[gw2_endpoint(path = "guild/:id/ranks", auth, test_params(id = led_guild(&client).await?))]
pub async fn ranks(&self, id: GuildId) -> Result<Vec<GuildRank>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/ranks")?).send().await
}

/// The guild vault sections.
#[gw2_endpoint(path = "guild/:id/stash", auth, test_params(id = led_guild(&client).await?))]
pub async fn stash(&self, id: GuildId) -> Result<Vec<GuildStashSection>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/stash")?).send().await
}

/// Decorations and other upgrades in storage.
#[gw2_endpoint(path = "guild/:id/storage", auth, test_params(id = led_guild(&client).await?))]
pub async fn storage(&self, id: GuildId) -> Result<Vec<GuildStorageEntry>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/storage")?).send().await
}

#[gw2_endpoint(path = "guild/:id/teams", auth, test_params(id = led_guild(&client).await?))]
pub async fn teams(&self, id: GuildId) -> Result<Vec<GuildTeam>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/teams")?).send().await
}

#[gw2_endpoint(path = "guild/:id/treasury", auth, test_params(id = led_guild(&client).await?))]
pub async fn treasury(&self, id: GuildId) -> Result<Vec<GuildTreasuryEntry>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/treasury")?).send().await
}

/// The upgrades the guild has built. Named apart from `client.guild().upgrades()`,
/// the upgrade catalogue.
#[gw2_endpoint(path = "guild/:id/upgrades", auth, parent = GuildEndpoint, test_params(id = led_guild(&client).await?))]
pub async fn unlocked_upgrades(&self, id: GuildId) -> Result<Vec<GuildUpgradeId>, Gw2ApiError> {
    self.0.request(guild_path(&id, "/upgrades")?).send().await
}
