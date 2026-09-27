//! The persistent store behind the memory cache: survives a restart (a fresh
//! memory cache over the same file), serves complete sets, drops old builds,
//! works offline, and leaves a newer schema alone.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wiremock::matchers::{path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::{Gw2Client, RateLimiter, ResourceCache, StaticStore};

/// Stand-in for a static, paged resource such as `/v2/recipes`.
#[gw2_endpoint(path = "teststatic", id_type = u32, paged, no_registry)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestStatic {
    pub id: TestStaticId,
    pub name: String,
}

/// A client with its own (empty) memory cache, so every read reaches the store:
/// what a restarted app sees.
fn client(server: &MockServer, store: &Arc<StaticStore>) -> Gw2Client {
    Gw2Client::builder()
        .base_url(format!("{}/v2", server.uri()))
        .cache(Arc::new(ResourceCache::new(100, None)))
        .store(store.clone())
        .rate_limiter(Arc::new(RateLimiter::new(300, 5)))
        .build()
}

struct TempDb(PathBuf);

impl TempDb {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("gw2-api-store-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDb(dir.join("static.db"))
    }
    fn path(&self) -> &Path {
        &self.0
    }
    fn open(&self) -> Arc<StaticStore> {
        Arc::new(StaticStore::open(self.path()).unwrap())
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        if let Some(dir) = self.0.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

async fn mock_build(server: &MockServer, build: u32) {
    Mock::given(path("/v2/build"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": build })))
        .mount(server)
        .await;
}

fn two_items() -> serde_json::Value {
    json!([{ "id": 1, "name": "one" }, { "id": 2, "name": "two" }])
}

#[tokio::test]
async fn a_restart_is_served_from_disk() {
    let db = TempDb::new("restart");
    let server = MockServer::start().await;
    mock_build(&server, 100).await;
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "1,2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(two_items()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/v2/teststatic/1"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;

    let first = client(&server, &db.open());
    assert_eq!(
        first
            .teststatic()
            .get_many([TestStaticId(1), TestStaticId(2)])
            .await
            .unwrap()
            .len(),
        2
    );
    drop(first);

    // A new process: new store handle, new memory cache, same file.
    let store = db.open();
    assert_eq!(store.entry_count().await, 2);
    let second = client(&server, &store);
    let many = second
        .teststatic()
        .get_many([TestStaticId(2), TestStaticId(1)])
        .await
        .unwrap();
    assert_eq!(
        many.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["two", "one"]
    );
    assert_eq!(second.teststatic().get(1u32).await.unwrap().name, "one");
}

#[tokio::test]
async fn a_complete_set_is_served_from_disk() {
    let db = TempDb::new("complete");
    let server = MockServer::start().await;
    mock_build(&server, 100).await;
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "all"))
        .respond_with(ResponseTemplate::new(200).set_body_json(two_items()))
        .expect(1)
        .mount(&server)
        .await;

    assert_eq!(
        client(&server, &db.open())
            .teststatic()
            .all()
            .await
            .unwrap()
            .len(),
        2
    );
    let again = client(&server, &db.open())
        .teststatic()
        .all()
        .await
        .unwrap();
    assert_eq!(again.len(), 2);
}

#[tokio::test]
async fn a_new_build_drops_stored_data() {
    let db = TempDb::new("build");
    let old = MockServer::start().await;
    mock_build(&old, 100).await;
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "all"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "id": 1, "name": "old" }])))
        .mount(&old)
        .await;
    client(&old, &db.open()).teststatic().all().await.unwrap();

    // Same base URL is part of the scope, so reuse `old` for the new build.
    old.reset().await;
    mock_build(&old, 101).await;
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "all"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "id": 1, "name": "new" }])))
        .expect(1)
        .mount(&old)
        .await;
    let fresh = client(&old, &db.open()).teststatic().all().await.unwrap();
    assert_eq!(fresh[0].name, "new");
}

#[tokio::test]
async fn offline_serves_the_last_known_build() {
    let db = TempDb::new("offline");
    let server = MockServer::start().await;
    mock_build(&server, 100).await;
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "1,2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(two_items()))
        .expect(1)
        .mount(&server)
        .await;
    client(&server, &db.open())
        .teststatic()
        .get_many([TestStaticId(1), TestStaticId(2)])
        .await
        .unwrap();

    // The API is down now (500 is not retried): the stored build still serves.
    server.reset().await;
    Mock::given(path("/v2/build"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let offline = client(&server, &db.open());
    assert_eq!(
        offline
            .teststatic()
            .get_many([TestStaticId(1), TestStaticId(2)])
            .await
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test]
async fn a_newer_schema_is_left_alone() {
    let db = TempDb::new("schema");
    {
        let conn = rusqlite::Connection::open(db.path()).unwrap();
        conn.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta VALUES ('schema_version', '999');",
        )
        .unwrap();
    }
    let store = db.open();
    assert!(store.is_enabled(), "falls back to memory, still usable");

    let conn = rusqlite::Connection::open(db.path()).unwrap();
    let has_resources: bool = conn
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'resources')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(!has_resources, "the newer file was not migrated");
}

/// Mocks a set without `ids=all` (like `/v2/recipes`): 400 for `ids=all`, an id
/// list, and one `?ids=` batch.
async fn mock_set_without_ids_all(server: &MockServer) {
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "all"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({ "text": "unable to use 'all' keyword for this API" })),
        )
        .mount(server)
        .await;
    Mock::given(path("/v2/teststatic"))
        .and(query_param("ids", "3,1,2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "id": 3, "name": "three" },
            { "id": 1, "name": "one" },
            { "id": 2, "name": "two" }
        ])))
        .expect(1)
        .mount(server)
        .await;
    Mock::given(path("/v2/teststatic"))
        .and(wiremock::matchers::query_param_is_missing("ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([3, 1, 2])))
        .mount(server)
        .await;
}

#[tokio::test]
async fn a_set_without_ids_all_is_fetched_by_id_batches_and_stored() {
    let db = TempDb::new("byids");
    let server = MockServer::start().await;
    mock_build(&server, 100).await;
    mock_set_without_ids_all(&server).await;

    let names: Vec<String> = client(&server, &db.open())
        .teststatic()
        .all()
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["three", "one", "two"], "id-list order");
    // Stored as complete: a restart makes no second batch request (expect(1)).
    assert_eq!(
        client(&server, &db.open())
            .teststatic()
            .all()
            .await
            .unwrap()
            .len(),
        3
    );
}

#[tokio::test]
async fn without_a_store_a_set_without_ids_all_is_fetched_by_id_batches() {
    let server = MockServer::start().await;
    mock_set_without_ids_all(&server).await;
    let client = Gw2Client::builder()
        .base_url(format!("{}/v2", server.uri()))
        .cache(Arc::new(ResourceCache::new(100, None)))
        .rate_limiter(Arc::new(RateLimiter::new(300, 5)))
        .build();
    assert_eq!(client.teststatic().all().await.unwrap().len(), 3);
}
