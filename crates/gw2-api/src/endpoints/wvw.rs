//! `/v2/wvw/*` endpoints — World vs. World reference data.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::guild::{GuildId, GuildUpgradeId};
use crate::error::Gw2ApiError;

/// A World vs. World team id (e.g. `11001`), as in `/v2/wvw/matches`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WvwTeamId(pub u32);

impl std::fmt::Display for WvwTeamId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Handle for `/v2/wvw/*`. Access via `client.wvw()`.
#[gw2_endpoint(path = "wvw", namespace)]
pub struct Wvw;

/// A WvW rank title.
#[gw2_endpoint(path = "wvw/ranks", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwRank {
    pub id: WvwRankId,
    pub title: String,
    /// The WvW rank from which the title applies.
    pub min_rank: u32,
}

/// A WvW ability (e.g. "Guard Killer").
#[gw2_endpoint(path = "wvw/abilities", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwAbility {
    pub id: WvwAbilityId,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub ranks: Vec<WvwAbilityRank>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwAbilityRank {
    /// Ability points needed for this rank.
    pub cost: u32,
    pub effect: String,
}

/// The upgrade path of a WvW objective type.
#[gw2_endpoint(path = "wvw/upgrades", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwUpgrade {
    pub id: WvwUpgradeId,
    pub tiers: Vec<WvwUpgradeTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwUpgradeTier {
    /// E.g. "Secured".
    pub name: String,
    /// Dolyak deliveries needed to reach the tier.
    pub yaks_required: u32,
    pub upgrades: Vec<WvwUpgradeEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwUpgradeEntry {
    pub name: String,
    pub description: String,
    pub icon: String,
}

// ── Matches (live data) ───────────────────────────────────────────────────────
//
// Not modelled: `wvw/matches/stats/:id/guilds/:guild_id` (404) and
// `wvw/matches/stats/:id/teams/:team/top/{kdr,kills}` (always `[]`, element
// shape undocumented), as of 2026-09-27.

/// One value per team colour.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamValues<T> {
    pub red: T,
    pub blue: T,
    pub green: T,
}

/// A running WvW match, with everything the overview, scores and stats return.
#[gw2_endpoint(path = "wvw/matches", id_type = String, paged, volatile)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMatch {
    /// Region and tier, e.g. `"2-1"`.
    pub id: WvwMatchId,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub scores: TeamValues<u32>,
    /// The main world or team of each side.
    pub worlds: TeamValues<u32>,
    /// All worlds and team ids on each side (world ids like 2001, team ids like 12001).
    pub all_worlds: TeamValues<Vec<u32>>,
    pub deaths: TeamValues<u32>,
    pub kills: TeamValues<u32>,
    pub victory_points: TeamValues<u32>,
    pub skirmishes: Vec<WvwSkirmish>,
    pub maps: Vec<WvwMatchMap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwSkirmish {
    pub id: u32,
    pub scores: TeamValues<u32>,
    pub map_scores: Vec<WvwMapScore>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMapScore {
    #[serde(rename = "type")]
    pub map_type: WvwMapType,
    pub scores: TeamValues<u32>,
}

/// One map of a match.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMatchMap {
    // TODO: MapId once /v2/maps is modelled.
    pub id: u32,
    #[serde(rename = "type")]
    pub map_type: WvwMapType,
    pub scores: TeamValues<u32>,
    pub bonuses: Vec<WvwMapBonus>,
    pub objectives: Vec<WvwMatchObjective>,
    pub deaths: TeamValues<u32>,
    pub kills: TeamValues<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMapBonus {
    #[serde(rename = "type")]
    pub bonus_type: WvwBonusType,
    pub owner: WvwTeamColor,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WvwBonusType {
    Bloodlust,
}

/// The state of an objective in a running match.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMatchObjective {
    pub id: WvwObjectiveId,
    #[serde(rename = "type")]
    pub objective_type: WvwObjectiveType,
    pub owner: WvwTeamColor,
    pub last_flipped: DateTime<Utc>,
    /// The guild that claimed it; `None` when unclaimed or not claimable.
    #[serde(default)]
    pub claimed_by: Option<GuildId>,
    #[serde(default)]
    pub claimed_at: Option<DateTime<Utc>>,
    /// War score per tick for the owner.
    pub points_tick: u32,
    /// War score for capturing it.
    pub points_capture: u32,
    /// Only on objectives with supply (camps, towers, keeps, castle).
    #[serde(default)]
    pub yaks_delivered: Option<u32>,
    /// Guild tactics slotted.
    #[serde(default)]
    pub guild_upgrades: Vec<GuildUpgradeId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WvwTeamColor {
    Red,
    Blue,
    Green,
    Neutral,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WvwMapType {
    Center,
    RedHome,
    BlueHome,
    GreenHome,
    EdgeOfTheMists,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WvwObjectiveType {
    Camp,
    Castle,
    Keep,
    Tower,
    Ruins,
    Spawn,
    Mercenary,
    Generic,
    Resource,
}

/// The start and end time and the sides of a running match.
#[gw2_endpoint(path = "wvw/matches/overview", id_type = WvwMatchId, paged, volatile)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMatchOverview {
    pub id: WvwMatchId,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub worlds: TeamValues<u32>,
    pub all_worlds: TeamValues<Vec<u32>>,
}

/// The scores of a running match.
#[gw2_endpoint(path = "wvw/matches/scores", id_type = WvwMatchId, paged, volatile)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMatchScores {
    pub id: WvwMatchId,
    pub scores: TeamValues<u32>,
    pub victory_points: TeamValues<u32>,
    pub skirmishes: Vec<WvwSkirmish>,
    pub maps: Vec<WvwMapScores>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMapScores {
    // TODO: MapId once /v2/maps is modelled.
    pub id: u32,
    #[serde(rename = "type")]
    pub map_type: WvwMapType,
    pub scores: TeamValues<u32>,
}

/// Kills and deaths of a running match.
#[gw2_endpoint(path = "wvw/matches/stats", id_type = WvwMatchId, paged, volatile)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMatchStats {
    pub id: WvwMatchId,
    pub deaths: TeamValues<u32>,
    pub kills: TeamValues<u32>,
    pub maps: Vec<WvwMapStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwMapStats {
    // TODO: MapId once /v2/maps is modelled.
    pub id: u32,
    #[serde(rename = "type")]
    pub map_type: WvwMapType,
    pub deaths: TeamValues<u32>,
    pub kills: TeamValues<u32>,
}

// ── Objectives (static) ───────────────────────────────────────────────────────

/// A WvW objective (camp, tower, keep, …).
#[gw2_endpoint(path = "wvw/objectives", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwObjective {
    /// Map and objective, e.g. `"96-62"`.
    pub id: WvwObjectiveId,
    pub name: String,
    pub sector_id: u32,
    #[serde(rename = "type")]
    pub objective_type: WvwObjectiveType,
    pub map_type: WvwMapType,
    // TODO: MapId once /v2/maps is modelled.
    pub map_id: u32,
    /// The objective's upgrade path.
    #[serde(default)]
    pub upgrade_id: Option<WvwUpgradeId>,
    /// Map position (x, y, z).
    #[serde(default)]
    pub coord: Option<[f64; 3]>,
    /// Label position on the map (x, y).
    #[serde(default)]
    pub label_coord: Option<[f64; 2]>,
    /// Map marker icon.
    #[serde(default)]
    pub marker: Option<String>,
    pub chat_link: String,
}

// ── Timers and guilds ─────────────────────────────────────────────────────────

/// Handle for `/v2/wvw/timers/*`. Access via `client.wvw().timers()`.
#[gw2_endpoint(path = "wvw/timers", namespace)]
pub struct WvwTimers;

/// When matchup lockout starts, per region.
#[gw2_endpoint(path = "wvw/timers/lockout")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwLockout {
    pub na: DateTime<Utc>,
    pub eu: DateTime<Utc>,
}

/// When the next team assignment happens, per region.
#[gw2_endpoint(path = "wvw/timers/teamAssignment", accessor = team_assignment)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WvwTeamAssignment {
    pub na: DateTime<Utc>,
    pub eu: DateTime<Utc>,
}

/// Handle for `/v2/wvw/guilds/*`. Access via `client.wvw().guilds()`.
#[gw2_endpoint(path = "wvw/guilds", namespace)]
pub struct WvwGuilds;

/// The WvW team of every guild in a region (`"na"` or `"eu"`).
#[gw2_endpoint(path = "wvw/guilds/:region", test_params(region = "na"))]
pub async fn teams(&self, region: &str) -> Result<HashMap<GuildId, WvwTeamId>, Gw2ApiError> {
    // The API sends the team ids as strings.
    let raw: HashMap<GuildId, String> = self.0.request(format!("/wvw/guilds/{region}")).send().await?;
    raw.into_iter()
        .map(|(guild, team)| {
            team.parse()
                .map(|t| (guild, WvwTeamId(t)))
                .map_err(|_| Gw2ApiError::Other(format!("wvw team id `{team}` is not a number")))
        })
        .collect()
}
