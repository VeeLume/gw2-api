//! The SQLite-backed [`StaticStore`] (feature `store`).

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, params};
use tracing::warn;

use super::BUILD_CHECK_INTERVAL;

/// Schema version this crate writes. Changes are additive only; see the module docs.
const SCHEMA_VERSION: u32 = 1;

/// Retry interval for `/v2/build` after a failed check (offline, API down).
const BUILD_RETRY_INTERVAL: Duration = Duration::from_secs(5 * 60);

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS resources (
    path  TEXT    NOT NULL,
    scope TEXT    NOT NULL,
    id    TEXT    NOT NULL,
    json  TEXT    NOT NULL,
    build INTEGER NOT NULL,
    PRIMARY KEY (path, scope, id)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS complete (
    path  TEXT    NOT NULL,
    scope TEXT    NOT NULL,
    build INTEGER NOT NULL,
    PRIMARY KEY (path, scope)
) WITHOUT ROWID;
";

static GLOBAL: LazyLock<Arc<StaticStore>> = LazyLock::new(|| {
    let store = match StaticStore::default_path() {
        Some(path) => StaticStore::open(&path).unwrap_or_else(|e| {
            warn!(path = %path.display(), error = %e, "static store unavailable, using memory");
            StaticStore::in_memory()
        }),
        None => {
            warn!("no local data directory, static store uses memory");
            StaticStore::in_memory()
        }
    };
    Arc::new(store)
});

/// The game build as this process knows it.
#[derive(Clone, Copy)]
struct BuildState {
    build: u32,
    /// When `/v2/build` was last asked, and whether it answered.
    checked: Option<(Instant, bool)>,
}

/// Persistent static-data store. See the [module docs][super].
pub struct StaticStore {
    /// `None` for the disabled store.
    conn: Option<Arc<Mutex<Connection>>>,
    build: Mutex<Option<BuildState>>,
    /// Held while one caller checks `/v2/build`, so a burst of first requests
    /// makes one call, not one each.
    build_check: tokio::sync::Mutex<()>,
}

impl std::fmt::Debug for StaticStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StaticStore")
            .field("enabled", &self.conn.is_some())
            .finish_non_exhaustive()
    }
}

impl StaticStore {
    /// The machine-wide store every app shares, opened on first use at
    /// [`default_path`][Self::default_path]. Falls back to an in-memory store
    /// (with a warning) if the file cannot be opened.
    pub fn global() -> Arc<StaticStore> {
        GLOBAL.clone()
    }

    /// `%LOCALAPPDATA%\Veelume\gw2-api\static.db` on Windows, the platform's
    /// local data directory elsewhere.
    pub fn default_path() -> Option<PathBuf> {
        directories::BaseDirs::new().map(|dirs| {
            dirs.data_local_dir()
                .join("Veelume")
                .join("gw2-api")
                .join("static.db")
        })
    }

    /// Open (or create) a store file. A file written by a newer schema than this
    /// crate knows is not touched: the store runs in memory instead.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.busy_timeout(Duration::from_secs(5))?;
        match schema_version(&conn)? {
            Some(v) if v > SCHEMA_VERSION => {
                warn!(
                    path = %path.display(),
                    file_schema = v,
                    crate_schema = SCHEMA_VERSION,
                    "static store written by a newer gw2-api, using memory",
                );
                Ok(Self::in_memory())
            }
            _ => Self::init(conn),
        }
    }

    /// A store that lives only as long as the process.
    pub fn in_memory() -> Self {
        let conn = Connection::open_in_memory().expect("in-memory SQLite always opens");
        Self::init(conn).expect("in-memory schema always applies")
    }

    /// A store that stores nothing.
    pub fn disabled() -> Self {
        Self {
            conn: None,
            build: Mutex::new(None),
            build_check: tokio::sync::Mutex::new(()),
        }
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(SCHEMA)?;
        conn.execute(
            "INSERT INTO meta (key, value) VALUES ('schema_version', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value
             WHERE CAST(value AS INTEGER) < CAST(excluded.value AS INTEGER)",
            [SCHEMA_VERSION.to_string()],
        )?;
        // The last build any app saw: served from until this process confirms it,
        // and kept if the API cannot be reached.
        let build = conn
            .query_row("SELECT value FROM meta WHERE key = 'build'", [], |r| {
                r.get::<_, String>(0)
            })
            .optional()?
            .and_then(|v| v.parse().ok())
            .map(|build| BuildState {
                build,
                checked: None,
            });
        Ok(Self {
            conn: Some(Arc::new(Mutex::new(conn))),
            build: Mutex::new(build),
            build_check: tokio::sync::Mutex::new(()),
        })
    }

    /// Whether this store keeps anything.
    pub fn is_enabled(&self) -> bool {
        self.conn.is_some()
    }

    /// Number of stored resources, across every path, scope and build.
    pub async fn entry_count(&self) -> u64 {
        self.with_conn(|c| {
            c.query_row("SELECT COUNT(*) FROM resources", [], |r| r.get::<_, i64>(0))
        })
        .await
        .map_or(0, |n| n as u64)
    }

    /// Drop every stored resource and completeness mark (the known build stays).
    pub async fn clear(&self) {
        self.with_conn(|c| c.execute_batch("DELETE FROM resources; DELETE FROM complete;"))
            .await;
    }

    // ── Used by the client operations ───────────────────────────────────────

    /// Stored JSON for those of `ids` fetched under `build`, in no particular order.
    pub(crate) async fn load(
        &self,
        path: &str,
        scope: &str,
        build: u32,
        ids: Vec<String>,
    ) -> Vec<String> {
        let (path, scope) = (path.to_owned(), scope.to_owned());
        self.with_conn(move |c| {
            let mut stmt = c.prepare_cached(
                "SELECT json FROM resources WHERE path = ?1 AND scope = ?2 AND id = ?3 AND build = ?4",
            )?;
            let mut out = Vec::with_capacity(ids.len());
            for id in &ids {
                if let Some(json) = stmt
                    .query_row(params![path, scope, id, build], |r| r.get(0))
                    .optional()?
                {
                    out.push(json);
                }
            }
            Ok(out)
        })
        .await
        .unwrap_or_default()
    }

    /// Every stored value of `path`, if the whole set was stored under `build`.
    pub(crate) async fn load_complete(
        &self,
        path: &str,
        scope: &str,
        build: u32,
    ) -> Option<Vec<String>> {
        let (path, scope) = (path.to_owned(), scope.to_owned());
        self.with_conn(move |c| {
            let complete: Option<u32> = c
                .query_row(
                    "SELECT build FROM complete WHERE path = ?1 AND scope = ?2",
                    params![path, scope],
                    |r| r.get(0),
                )
                .optional()?;
            if complete != Some(build) {
                return Ok(None);
            }
            let mut stmt = c.prepare(
                "SELECT json FROM resources WHERE path = ?1 AND scope = ?2 AND build = ?3",
            )?;
            let rows = stmt
                .query_map(params![path, scope, build], |r| r.get(0))?
                .collect::<rusqlite::Result<Vec<String>>>()?;
            Ok(Some(rows))
        })
        .await
        .flatten()
    }

    /// Store `(id, json)` rows under `build`; `complete` marks them as the whole set.
    pub(crate) async fn save(
        &self,
        path: &str,
        scope: &str,
        build: u32,
        rows: Vec<(String, String)>,
        complete: bool,
    ) {
        let (path, scope) = (path.to_owned(), scope.to_owned());
        self.with_conn(move |c| {
            let tx = c.transaction()?;
            {
                let mut stmt = tx.prepare_cached(
                    "INSERT INTO resources (path, scope, id, json, build) VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(path, scope, id) DO UPDATE SET json = excluded.json, build = excluded.build",
                )?;
                for (id, json) in &rows {
                    stmt.execute(params![path, scope, id, json, build])?;
                }
            }
            if complete {
                tx.execute(
                    "INSERT INTO complete (path, scope, build) VALUES (?1, ?2, ?3)
                     ON CONFLICT(path, scope) DO UPDATE SET build = excluded.build",
                    params![path, scope, build],
                )?;
            }
            tx.commit()
        })
        .await;
    }

    /// The build to serve, and whether it was confirmed recently enough that
    /// `/v2/build` need not be asked again.
    pub(crate) fn known_build(&self) -> Option<(u32, bool)> {
        let state = (*self.build.lock().unwrap())?;
        let fresh = match state.checked {
            Some((at, true)) => at.elapsed() < BUILD_CHECK_INTERVAL,
            Some((at, false)) => at.elapsed() < BUILD_RETRY_INTERVAL,
            None => false,
        };
        Some((state.build, fresh))
    }

    /// Held while checking `/v2/build`.
    pub(crate) async fn build_check_guard(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.build_check.lock().await
    }

    /// Record the build `/v2/build` just answered. A new build drops every row
    /// of older builds: they would never be served again.
    pub(crate) async fn set_build(&self, build: u32) {
        *self.build.lock().unwrap() = Some(BuildState {
            build,
            checked: Some((Instant::now(), true)),
        });
        self.with_conn(move |c| {
            let tx = c.transaction()?;
            tx.execute(
                "INSERT INTO meta (key, value) VALUES ('build', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [build.to_string()],
            )?;
            tx.execute("DELETE FROM resources WHERE build <> ?1", [build])?;
            tx.execute("DELETE FROM complete WHERE build <> ?1", [build])?;
            tx.commit()
        })
        .await;
    }

    /// `/v2/build` could not be reached: keep serving the known build, and try
    /// again after [`BUILD_RETRY_INTERVAL`].
    pub(crate) fn mark_build_check_failed(&self) {
        if let Some(state) = self.build.lock().unwrap().as_mut() {
            state.checked = Some((Instant::now(), false));
        }
    }

    /// Run `f` on the connection off the async runtime. Errors are logged and
    /// become `None`: the store never fails a request.
    async fn with_conn<T, F>(&self, f: F) -> Option<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> rusqlite::Result<T> + Send + 'static,
    {
        let conn = self.conn.clone()?;
        let result = tokio::task::spawn_blocking(move || {
            let mut conn = conn.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            f(&mut conn)
        })
        .await;
        match result {
            Ok(Ok(value)) => Some(value),
            Ok(Err(e)) => {
                warn!(error = %e, "static store query failed");
                None
            }
            Err(e) => {
                warn!(error = %e, "static store task failed");
                None
            }
        }
    }
}

fn schema_version(conn: &Connection) -> rusqlite::Result<Option<u32>> {
    let has_meta: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'meta')",
        [],
        |r| r.get(0),
    )?;
    if !has_meta {
        return Ok(None);
    }
    Ok(conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'schema_version'",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()?
        .and_then(|v| v.parse().ok()))
}
