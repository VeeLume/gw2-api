//! A volatile resource (live public data such as trade prices) must bypass the
//! static cache on every path that fills it.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::json;
use wiremock::matchers::{path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::{Patchable, Resource};
use crate::{Gw2Client, RateLimiter, ResourceCache};

/// Stand-in for `/v2/commerce/prices`, written by hand until the macro has a
/// `volatile` flag.
#[derive(Debug, Clone, Deserialize)]
struct TestPrice {
    id: u32,
    buy: u32,
}

impl Resource for TestPrice {
    type Id = u32;
    type Parent = ();
    const PATH: &'static str = "testprices";
    const VOLATILE: bool = true;
    fn id(&self) -> &u32 {
        &self.id
    }
}

impl Patchable for TestPrice {}

fn client(server: &MockServer, cache: Arc<ResourceCache>) -> Gw2Client {
    Gw2Client::builder()
        .base_url(format!("{}/v2", server.uri()))
        .cache(cache)
        .rate_limiter(Arc::new(RateLimiter::new(300, 5)))
        .build()
}

#[tokio::test]
async fn volatile_get_and_get_many_bypass_the_static_cache() {
    let server = MockServer::start().await;
    Mock::given(path("/v2/testprices/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": 1, "buy": 10 })))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(path("/v2/testprices"))
        .and(query_param("ids", "1,2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "id": 1, "buy": 10 },
            { "id": 2, "buy": 20 }
        ])))
        .expect(2)
        .mount(&server)
        .await;

    let cache = Arc::new(ResourceCache::new(100, None));
    let client = client(&server, cache.clone());
    for _ in 0..2 {
        let p: TestPrice = client.get(1u32).await.unwrap();
        assert_eq!(p.buy, 10);
        let many: Vec<TestPrice> = client.get_many([1u32, 2]).await.unwrap();
        assert_eq!(many.len(), 2);
    }
    assert_eq!(cache.entry_count().await, 0);
}
