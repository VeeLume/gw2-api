//! `/v2/account/pvp/*`.

use gw2_api_macros::gw2_endpoint;

use crate::endpoints::account::AccountEndpoint;

/// Handle for `/v2/account/pvp/*`. Access via `client.account().pvp()`.
/// (`/v2/account/pvp` itself is a 404.)
#[gw2_endpoint(path = "account/pvp", namespace, auth, no_registry)]
pub struct AccountPvp;

/// Unlocked Mist Champion skins, as [`PvpHeroSkin`](crate::endpoints::pvp::PvpHeroSkin) ids.
/// No endpoint resolves a single skin id, so they stay numbers.
#[gw2_endpoint(path = "account/pvp/heroes", auth, collection, item = u32)]
pub struct AccountPvpHeroes;
