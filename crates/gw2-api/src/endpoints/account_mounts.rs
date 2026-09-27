//! `/v2/account/mounts/*` — unlocked mounts and mount skins.
//!
//! Kept apart from `account_unlocks` because handle names come from the last path
//! segment: `account/mounts/skins` and `account/skins` would both be `SkinsEndpoint`.

use gw2_api_macros::gw2_endpoint;

use crate::endpoints::account::AccountEndpoint;
use crate::endpoints::mounts::{MountSkinId, MountTypeId};

/// Handle for `/v2/account/mounts/*`. Access via `client.account().mounts()`.
#[gw2_endpoint(path = "account/mounts", namespace, auth)]
pub struct AccountMounts;

/// Unlocked mount skins.
#[gw2_endpoint(path = "account/mounts/skins", auth, collection, item = MountSkinId)]
pub struct AccountMountSkins;

/// Unlocked mounts.
#[gw2_endpoint(path = "account/mounts/types", auth, collection, item = MountTypeId)]
pub struct AccountMountTypes;
