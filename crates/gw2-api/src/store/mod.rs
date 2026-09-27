//! Persistent store for **static game data**, shared across processes.
//!
//! The second tier behind [`ResourceCache`][crate::cache::ResourceCache]:
//! lookups go memory → this store → API. Static data (items, recipes, …) only
//! changes with a game build, so a restarted app should not pay the full bulk
//! sync again; "300 requests to warm up" becomes "one `/v2/build` to confirm
//! nothing changed". One SQLite file per machine
//! (`%LOCALAPPDATA%\Veelume\gw2-api\static.db` from [`StaticStore::global`]) is
//! the coordination point between every app using this crate.
//!
//! - **Raw API JSON, one generic table** keyed `(path, scope, id)`, where the
//!   scope is the client's base URL, language and schema version (the same key
//!   the memory cache uses). Stored *before* [`Patchable`][crate::Patchable]
//!   runs, so a new patch applies to stored data without a resync.
//! - **Invalidated by game build.** Every row carries the build it was fetched
//!   under; only rows of the current build are served. The build is checked at
//!   most once per [`BUILD_CHECK_INTERVAL`]; when `/v2/build` cannot be reached,
//!   the last known build stands, so an offline app keeps working from disk.
//! - **Complete sets.** After `all()` fetched a whole resource, the store marks
//!   it complete for that build, and the next `all()` is served from disk.
//! - **Only static data.** `auth` and volatile resources never reach it.
//! - **Additive schema only.** Several apps may run different crate versions
//!   against one file; a file newer than this crate understands is left alone
//!   and the store falls back to an in-memory database for the process.
//! - **Failures never fail a request.** A read error is a miss, a write error is
//!   logged; the API answer is returned either way.
//!
//! The store is opt-in per client, via
//! [`ClientBuilder::store`][crate::client::ClientBuilder::store]. It needs the
//! `store` feature; without it [`StaticStore`] exists but stores nothing.

use std::time::Duration;

/// How often the game build is re-checked against `/v2/build`.
pub const BUILD_CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);

#[cfg(feature = "store")]
mod sqlite;

#[cfg(feature = "store")]
pub use sqlite::StaticStore;

#[cfg(all(test, feature = "store"))]
mod tests;

/// Stand-in without the `store` feature: stores nothing, costs nothing.
#[cfg(not(feature = "store"))]
#[derive(Debug, Default)]
pub struct StaticStore;

#[cfg(not(feature = "store"))]
impl StaticStore {
    /// A store that stores nothing.
    pub fn disabled() -> Self {
        StaticStore
    }

    /// Whether this store keeps anything. Always `false` without the `store` feature.
    pub fn is_enabled(&self) -> bool {
        false
    }

    /// Number of stored resources. Always `0` without the `store` feature.
    pub async fn entry_count(&self) -> u64 {
        0
    }

    /// Drop everything stored. A no-op without the `store` feature.
    pub async fn clear(&self) {}

    pub(crate) async fn load(
        &self,
        _path: &str,
        _scope: &str,
        _build: u32,
        _ids: Vec<String>,
    ) -> Vec<String> {
        Vec::new()
    }

    pub(crate) async fn load_complete(
        &self,
        _path: &str,
        _scope: &str,
        _build: u32,
    ) -> Option<Vec<String>> {
        None
    }

    pub(crate) async fn save(
        &self,
        _path: &str,
        _scope: &str,
        _build: u32,
        _rows: Vec<(String, String)>,
        _complete: bool,
    ) {
    }

    pub(crate) fn known_build(&self) -> Option<(u32, bool)> {
        None
    }

    pub(crate) async fn build_check_guard(&self) {}

    pub(crate) async fn set_build(&self, _build: u32) {}

    pub(crate) fn mark_build_check_failed(&self) {}
}
