# poster-api-sdk

Unofficial, strongly typed, asynchronous Rust SDK for the Poster POS Web API.

> **Unofficial project.** Not affiliated with or endorsed by Poster / joinposter.com.

The caller supplies the token at instantiation; the crate reads no environment
variable, config file or secret store. It is a standalone library with no
application integration. See [`docs/concepts.md`](docs/concepts.md) for how
the client, executor and retry state are structured.

## Install

```toml
[dependencies]
poster-api-sdk = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The SDK requires a Tokio runtime (it is a direct dependency, used for
timeouts/retries); the example uses `#[tokio::main]`.

## Quick start (synthetic example)

```rust
use poster_api_sdk::{Client, GetCategoriesParams};

#[tokio::main]
async fn main() {
    // Synthetic placeholder token - never a real credential.
    let client = Client::with_defaults("synthetic-token").unwrap();
    let categories = client
        .menu_get_categories(&GetCategoriesParams { fiscal: Some(1), id_1c: None })
        .await
        .unwrap();
    for category in categories {
        println!("{} {}", category.category_id, category.category_name);
    }
}
```

## Coverage

**177 of 208** operations in the Poster Web API surface are implemented as
typed methods with contract tests; the remaining **31** are blocked stubs /
unavailable operations that return `PosterError::Blocked` without making an
HTTP request. The full per-operation table, including each blocked
operation's disposition, is in [`docs/coverage-ledger.md`](docs/coverage-ledger.md).
API contract descriptions are based on the official Poster Web API documentation.

## Error model, retries and mutation safety

- `PosterError` distinguishes `Blocked`, `Transport`, `Http`,
  `InvalidResponse` and `OutcomeUnknown`. See
  [`docs/error-model.md`](docs/error-model.md).
- Read-only operations retry within a total deadline on transport failures
  and HTTP 429/5xx, honouring `Retry-After`. Mutations are never retried:
  a lost response surfaces as `PosterError::OutcomeUnknown` - reconcile by
  reading before any retry.
- Base URL defaults to `https://joinposter.com`; plain HTTP is accepted only
  for loopback mock servers when explicitly allowed in configuration.
- No automatic mutation replay, no application-level cache, queue or rate
  limiter. Clones share immutable config and pooled transport; each call
  owns its request, response, deadline and retry state. Conflicting
  concurrent mutations have no ordering, deduplication or serialization
  guarantee.

## Live smoke examples

The `examples/live_smoke*.rs` binaries are **manual only**. They make no
network call unless both `POSTER_API_SDK_LIVE_SMOKE=1` (and the per-area
gate, e.g. `POSTER_API_SDK_LIVE_ACCESS=1`) and `POSTER_API_SDK_LIVE_TOKEN`
are set explicitly, and they require an explicitly authorized test account.
CI never runs them. No credentials are stored in this repository.

## Contributing

See [`docs/development-rules.md`](docs/development-rules.md) for how to add
a method, the contract-test requirement, and the fmt/clippy/test gates.

## License

[MIT](LICENSE) - Copyright (c) 2026 Lokkie's Org.
