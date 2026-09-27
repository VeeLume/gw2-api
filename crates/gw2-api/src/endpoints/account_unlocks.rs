//! `/v2/account/*` unlock and daily-progress lists.
//!
//! Each returns the ids of what the account has unlocked (or done since the last
//! reset), resolvable against the matching static endpoint. The structs here are
//! markers; `.get()` returns the id list.
//!
//! Path → accessor: `"account/dyes"` → `client.account().dyes().get()`, and so on.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::account::AccountEndpoint;
use crate::endpoints::colors::ColorId;
use crate::endpoints::dailycrafting::DailyCraftId;
use crate::endpoints::emotes::EmoteId;
use crate::endpoints::finishers::FinisherId;
use crate::endpoints::gliders::GliderId;
use crate::endpoints::jadebots::JadeBotId;
use crate::endpoints::mailcarriers::MailCarrierId;
use crate::endpoints::mapchests::MapChestId;
use crate::endpoints::minis::MiniId;
use crate::endpoints::novelties::NoveltyId;
use crate::endpoints::outfits::OutfitId;
use crate::endpoints::recipes::RecipeId;
use crate::endpoints::skiffs::SkiffId;
use crate::endpoints::skins::SkinId;
use crate::endpoints::titles::TitleId;
use crate::endpoints::worldbosses::WorldBossId;

// ── Unlocks ───────────────────────────────────────────────────────────────────

/// Unlocked dyes.
#[gw2_endpoint(path = "account/dyes", auth, collection, item = ColorId)]
pub struct AccountDyes;

/// Unlocked miniatures.
#[gw2_endpoint(path = "account/minis", auth, collection, item = MiniId)]
pub struct AccountMinis;

/// Unlocked skins (wardrobe).
#[gw2_endpoint(path = "account/skins", auth, collection, item = SkinId)]
pub struct AccountSkins;

/// Unlocked titles.
#[gw2_endpoint(path = "account/titles", auth, collection, item = TitleId)]
pub struct AccountTitles;

/// Unlocked glider skins.
#[gw2_endpoint(path = "account/gliders", auth, collection, item = GliderId)]
pub struct AccountGliders;

/// Unlocked mail carriers.
#[gw2_endpoint(path = "account/mailcarriers", auth, collection, item = MailCarrierId)]
pub struct AccountMailCarriers;

/// Unlocked outfits.
#[gw2_endpoint(path = "account/outfits", auth, collection, item = OutfitId)]
pub struct AccountOutfits;

/// Unlocked novelties.
#[gw2_endpoint(path = "account/novelties", auth, collection, item = NoveltyId)]
pub struct AccountNovelties;

/// Unlocked emotes (only the unlockable ones).
#[gw2_endpoint(path = "account/emotes", auth, collection, item = EmoteId)]
pub struct AccountEmotes;

/// Unlocked jade bot skins.
#[gw2_endpoint(path = "account/jadebots", auth, collection, item = JadeBotId)]
pub struct AccountJadeBots;

/// Unlocked skiff skins.
#[gw2_endpoint(path = "account/skiffs", auth, collection, item = SkiffId)]
pub struct AccountSkiffs;

/// Learned crafting recipes.
#[gw2_endpoint(path = "account/recipes", auth, collection, item = RecipeId)]
pub struct AccountRecipes;

/// An unlocked finisher.
#[gw2_endpoint(path = "account/finishers", auth, collection)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountFinisher {
    pub id: FinisherId,
    /// `false` for finishers with a limited number of uses.
    pub permanent: bool,
    /// Uses left, for non-permanent finishers.
    #[serde(default)]
    pub quantity: Option<u32>,
}

// ── Done since the last reset ─────────────────────────────────────────────────

/// Dungeon paths completed since the daily reset, as path ids (e.g. `"ac_story"`),
/// see [`DungeonPath`](crate::endpoints::dungeons::DungeonPath).
// No endpoint resolves a single path id, so they stay strings.
#[gw2_endpoint(path = "account/dungeons", auth, collection, item = String)]
pub struct AccountDungeons;

/// Raid encounters cleared since the weekly reset, as event ids (e.g. `"vale_guardian"`),
/// see [`RaidEvent`](crate::endpoints::raids::RaidEvent).
// No endpoint resolves a single event id, so they stay strings.
#[gw2_endpoint(path = "account/raids", auth, collection, item = String)]
pub struct AccountRaids;

/// Hero's choice chests opened since the daily reset.
#[gw2_endpoint(path = "account/mapchests", auth, collection, item = MapChestId)]
pub struct AccountMapChests;

/// World bosses killed since the daily reset.
#[gw2_endpoint(path = "account/worldbosses", auth, collection, item = WorldBossId)]
pub struct AccountWorldBosses;

/// Time-gated crafts made since the daily reset.
#[gw2_endpoint(path = "account/dailycrafting", auth, collection, item = DailyCraftId)]
pub struct AccountDailyCrafting;
