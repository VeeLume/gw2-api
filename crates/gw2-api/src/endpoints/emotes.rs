//! `/v2/emotes` endpoint — unlockable emotes.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// An unlockable emote (e.g. "Bless"). The basic emotes are not listed.
#[gw2_endpoint(path = "emotes", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Emote {
    pub id: EmoteId,
    /// The chat commands, in every client language (e.g. `/bless`, `/segnen`).
    pub commands: Vec<String>,
    /// Items that unlock the emote.
    pub unlock_items: Vec<ItemId>,
}
