# gw2-api

A type-safe Rust client for the [Guild Wars 2 API v2](https://wiki.guildwars2.com/wiki/API:2).

- Every active route of `/v2.json` is modelled, with every field the API sends.
- Typed ids (`ItemId`, `RecipeId`, …) and a client that only offers account
  endpoints once it holds an API key.
- One rate limiter and one static-data cache per process, matching the API's
  per-IP limit (burst 300, 5 requests/s).
- Optional persistent SQLite store for static data (feature `store`), invalidated
  by the game build.
- Known permanent data errors of the API are patched after parsing.

## Use

The crate is not on crates.io; depend on the repository:

```toml
[dependencies]
gw2-api = { git = "https://github.com/VeeLume/gw2-api", branch = "main" }
```

```rust
use gw2_api::Gw2Client;
use gw2_api::endpoints::items::ItemId;

// Public endpoints
let client = Gw2Client::new();
let item = client.items().get(ItemId(19976)).await?;
let prices = client.commerce().prices().get(ItemId(19976)).await?;

// Account endpoints; shares the rate limiter and cache of `client`
let account = client.authenticate("your-api-key")?;
let wallet = account.account().wallet().get().await?;
```

ID resources offer `get`, `get_many`, `list_ids` and `all`; paged ones also `pages`.
`with_language` and `with_schema_version` derive a client for another language or
schema version.

To keep static data on disk between runs, enable the `store` feature and opt in:

```rust
use gw2_api::Gw2Client;
use gw2_api::store::StaticStore;

let client = Gw2Client::builder().store(StaticStore::global()).build();
```

## Workspace

| Crate | Purpose |
|---|---|
| `crates/gw2-api` | The library |
| `crates/gw2-api-macros` | `#[gw2_endpoint]`, `#[gw2_enum]`, `#[gw2_tagged_union]` |
| `crates/gw2-api-cli` | Developer CLI for validating the models against the live API |

## Development

```bash
cargo test --workspace                           # unit + wiremock tests, no live calls
cargo clippy --workspace --all-targets
cargo run -p gw2-api-cli -- list --diff          # coverage against the live /v2.json
cargo run -p gw2-api-cli -- single --all --keep-going
cargo run -p gw2-api-cli -- check --all          # every item of every endpoint; slow
```

The CLI reads `GW2_API_KEY` from `.env` for the account endpoints.

[CLAUDE.md](CLAUDE.md) describes the architecture, the macro flags and the
conventions for adding or changing an endpoint.

## License

[MIT](LICENSE)
