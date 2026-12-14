//! `/v2/account/buildstorage` and `/v2/account/wvw`.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::endpoints::account::AccountEndpoint;
use crate::endpoints::characters::CharacterBuild;
use crate::endpoints::guild::GuildId;
use crate::endpoints::wvw::WvwTeamId;
use crate::error::Gw2ApiError;

/// All builds in the account's build storage, in slot order.
///
/// The endpoint lists slot numbers and returns builds for `?ids=`; the builds carry
/// no id of their own, so this fetches them all at once.
#[gw2_endpoint(path = "account/buildstorage", auth)]
pub async fn buildstorage(&self) -> Result<Vec<CharacterBuild>, Gw2ApiError> {
    self.0
        .request("/account/buildstorage")
        .param("ids", "all")
        .send()
        .await
}

/// The account's World vs. World team and guild.
#[gw2_endpoint(path = "account/wvw", auth)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountWvwTeam {
    /// 0 when not assigned.
    pub team: WvwTeamId,
    /// The WvW guild.
    #[serde(default)]
    pub guild: Option<GuildId>,
}
