//! `/v2/pvp/*` endpoints — PvP reference data.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::client::segment;
use crate::common::Profession;
use crate::endpoints::finishers::FinisherId;
use crate::endpoints::guild::GuildId;
use crate::endpoints::items::{AttributeType, ItemId};
use crate::endpoints::maps::MapId;
use crate::error::Gw2ApiError;

/// Handle for `/v2/pvp/*`. Access via `client.pvp()`.
#[gw2_endpoint(path = "pvp", namespace)]
pub struct Pvp;

/// A PvP amulet.
#[gw2_endpoint(path = "pvp/amulets", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpAmulet {
    pub id: PvpAmuletId,
    pub name: String,
    pub icon: String,
    /// Attribute bonuses the amulet gives.
    pub attributes: HashMap<AttributeType, u32>,
}

/// A PvP rank (e.g. "Rabbit") and the finisher it unlocks.
#[gw2_endpoint(path = "pvp/ranks", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpRank {
    pub id: PvpRankId,
    pub finisher_id: FinisherId,
    pub name: String,
    pub icon: String,
    pub min_rank: u32,
    pub max_rank: u32,
    pub levels: Vec<PvpRankLevel>,
}

/// Rank points needed per level band of a PvP rank.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpRankLevel {
    pub min_rank: u32,
    pub max_rank: u32,
    pub points: u32,
}

/// A Mist Champion (Stronghold hero).
#[gw2_endpoint(path = "pvp/heroes", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpHero {
    /// A GUID.
    pub id: PvpHeroId,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub hero_type: PvpHeroType,
    pub stats: PvpHeroStats,
    /// Image URLs for the hero selection screen.
    pub overlay: String,
    pub underlay: String,
    pub skins: Vec<PvpHeroSkin>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpHeroType {
    #[serde(rename = "Offensive Hero")]
    Offensive,
    #[serde(rename = "Defensive Hero")]
    Defensive,
    #[serde(rename = "Specialist Hero")]
    Specialist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpHeroStats {
    pub offense: u32,
    pub defense: u32,
    pub speed: u32,
}

/// A skin of a Mist Champion. Its id is what `/v2/account/pvp/heroes` lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpHeroSkin {
    pub id: u32,
    pub name: String,
    pub icon: String,
    /// Whether this is the hero's default skin.
    pub default: bool,
    pub unlock_items: Vec<ItemId>,
}

// ── Seasons and leaderboards ──────────────────────────────────────────────────

/// A PvP league season.
#[gw2_endpoint(path = "pvp/seasons", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpSeason {
    /// A GUID.
    pub id: PvpSeasonId,
    pub name: String,
    /// Missing on a few old seasons.
    #[serde(default)]
    pub start: Option<DateTime<Utc>>,
    #[serde(default)]
    pub end: Option<DateTime<Utc>>,
    pub active: bool,
    pub divisions: Vec<PvpDivision>,
    /// Missing on some seasons.
    #[serde(default)]
    pub ranks: Vec<PvpSeasonRank>,
    pub leaderboards: PvpLeaderboards,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpDivision {
    pub name: String,
    #[serde(default)]
    pub flags: Vec<PvpDivisionFlag>,
    pub large_icon: String,
    pub small_icon: String,
    pub pip_icon: String,
    pub tiers: Vec<PvpDivisionTier>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpDivisionFlag {
    CanLosePoints,
    CanLoseTiers,
    Repeatable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpDivisionTier {
    /// Pips needed to finish the tier.
    pub points: u32,
}

/// A league badge rank (e.g. "Bronze").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpSeasonRank {
    pub name: String,
    pub description: String,
    pub icon: String,
    pub overlay: String,
    pub overlay_small: String,
    pub tiers: Vec<PvpSeasonRankTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpSeasonRankTier {
    pub rating: u32,
}

/// The leaderboards a season has.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpLeaderboards {
    #[serde(default)]
    pub ladder: Option<PvpLeaderboard>,
    #[serde(default)]
    pub legendary: Option<PvpLeaderboard>,
    #[serde(default)]
    pub guild: Option<PvpLeaderboard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpLeaderboard {
    pub settings: PvpLeaderboardSettings,
    pub scorings: Vec<PvpScoring>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpLeaderboardSettings {
    pub name: String,
    /// `null` in all current data.
    #[serde(default)]
    pub duration: Option<u64>,
    /// The id of the scoring that ranks the board.
    pub scoring: String,
    pub tiers: Vec<PvpLeaderboardTier>,
}

/// A rank band of a leaderboard. `range` is ranks (`[250, 1]`) or, on percentile
/// boards, fractions (`[1, 0.95]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpLeaderboardTier {
    pub range: [f64; 2],
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default, rename = "type")]
    pub tier_type: Option<PvpLeaderboardTierType>,
    #[serde(default)]
    pub name: Option<String>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpLeaderboardTierType {
    Rank,
}

/// A value a leaderboard tracks (e.g. rating, wins).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpScoring {
    pub id: String,
    #[serde(rename = "type")]
    pub scoring_type: PvpScoringType,
    pub name: String,
    pub description: String,
    pub ordering: PvpScoringOrdering,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpScoringType {
    Integer,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpScoringOrdering {
    MoreIsBetter,
    LessIsBetter,
}

/// One row of a leaderboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpLeaderboardEntry {
    /// Account name, or the guild name on guild boards.
    #[serde(default)]
    pub name: Option<String>,
    /// Guild id (guild boards).
    #[serde(default)]
    pub id: Option<GuildId>,
    /// Team name (guild boards).
    #[serde(default)]
    pub team: Option<String>,
    #[serde(default)]
    pub team_id: Option<u32>,
    pub rank: u32,
    /// When the rank was reached.
    pub date: DateTime<Utc>,
    pub scores: Vec<PvpScore>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpScore {
    /// A [`PvpScoring`] id.
    pub id: String,
    pub value: i64,
}

/// The newest season, for the registry smoke tests.
#[doc(hidden)]
pub async fn latest_season<S: crate::client::auth::AuthState>(
    client: &crate::client::Gw2Client<S>,
) -> Result<PvpSeasonId, String> {
    let ids = client
        .pvp()
        .seasons()
        .list_ids()
        .await
        .map_err(|e| e.to_string())?;
    ids.into_iter()
        .last()
        .ok_or_else(|| "no PvP seasons".to_string())
}

/// The leaderboard names of a season (e.g. `["ladder"]`).
#[gw2_endpoint(path = "pvp/seasons/:id/leaderboards", test_params(season = latest_season(&client).await?))]
pub async fn leaderboards(
    &self,
    season: impl Into<PvpSeasonId>,
) -> Result<Vec<String>, Gw2ApiError> {
    self.0
        .request(format!(
            "/pvp/seasons/{}/leaderboards",
            segment(season.into())?
        ))
        .send()
        .await
}

/// All rows of a leaderboard of a season in a region (`board`: e.g. `"ladder"`;
/// `region`: `"na"` or `"eu"`).
#[gw2_endpoint(
    path = "pvp/seasons/:id/leaderboards/:board/:region",
    parent = SeasonsEndpoint,
    test_params(season = latest_season(&client).await?, board = "ladder", region = "na")
)]
pub async fn leaderboard(
    &self,
    season: impl Into<PvpSeasonId>,
    board: &str,
    region: &str,
) -> Result<Vec<PvpLeaderboardEntry>, Gw2ApiError> {
    let path = format!(
        "/pvp/seasons/{}/leaderboards/{}/{}",
        segment(season.into())?,
        segment(board)?,
        segment(region)?
    );
    self.0.fetch_all_pages(&path).await
}

// ── Account ───────────────────────────────────────────────────────────────────

/// PvP rank and win/loss statistics of the account.
#[gw2_endpoint(path = "pvp/stats", auth)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpStats {
    pub pvp_rank: u32,
    pub pvp_rank_points: u32,
    /// Level-ups past rank 80.
    pub pvp_rank_rollovers: u32,
    pub aggregate: PvpWinLoss,
    /// Keyed by lowercase profession name (e.g. `"engineer"`).
    pub professions: HashMap<String, PvpWinLoss>,
    /// Keyed by ladder (e.g. `"ranked"`, `"2v2ranked"`).
    pub ladders: HashMap<String, PvpWinLoss>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpWinLoss {
    pub wins: u32,
    pub losses: u32,
    pub desertions: u32,
    pub byes: u32,
    pub forfeits: u32,
}

/// League standing in one season.
#[gw2_endpoint(path = "pvp/standings", auth, collection)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpStanding {
    pub current: PvpStandingProgress,
    pub best: PvpStandingProgress,
    pub season_id: PvpSeasonId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpStandingProgress {
    pub total_points: u32,
    pub division: u32,
    pub tier: u32,
    pub points: u32,
    pub repeats: u32,
    /// In `current` only, for rated seasons.
    #[serde(default)]
    pub rating: Option<u32>,
    #[serde(default)]
    pub decay: Option<u32>,
}

/// A recent PvP match of the account (the last 10).
#[gw2_endpoint(path = "pvp/games", id_type = String, auth, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpGame {
    /// A GUID.
    pub id: PvpGameId,
    pub map_id: MapId,
    pub started: DateTime<Utc>,
    pub ended: DateTime<Utc>,
    pub result: PvpGameResult,
    pub team: PvpTeam,
    pub profession: Profession,
    pub scores: PvpScores,
    pub rating_type: PvpRatingType,
    /// Negative after a loss.
    pub rating_change: i32,
    #[serde(default)]
    pub season: Option<PvpSeasonId>,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpGameResult {
    Victory,
    Defeat,
    Forfeit,
    Desertion,
    Bye,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpTeam {
    Red,
    Blue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvpScores {
    pub red: u32,
    pub blue: u32,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PvpRatingType {
    /// Placement rounds at the start of a season.
    Placeholder,
    Ranked,
    #[serde(rename = "2v2Ranked")]
    Ranked2v2,
    #[serde(rename = "3v3Ranked")]
    Ranked3v3,
    CtFRanked,
    Unranked,
    /// Custom arenas.
    #[serde(rename = "None")]
    CustomArena,
}
