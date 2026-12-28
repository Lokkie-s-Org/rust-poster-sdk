# Concepts

- **Client**: constructed with a caller-supplied token (memory only) and a
  `ClientConfig`. `Clone + Send + Sync`; clones share an `Arc` holding the
  immutable config and the pooled `reqwest` transport.
- **Executor**: one private request executor behind `Client`. It builds URLs
  centrally (`route.rs`: legacy `/{domain}.{method}`, REST `/api/v2/...`,
  `POST /api/orders`, `/api/storage/...`), always adds `format=json` and
  the `token` query parameter, disables redirects, and enforces per-request
  and total-deadline timeouts. No domain-name heuristics choose routes.
- **RequestSpec**: separates request shape (verb, path, query, JSON body)
  from transport. Reads are GET with query params; writes are POST with a
  JSON body, as documented for the operation.
- **Pagination**: one explicit page by default. Optional parameters stay
  `Option` end-to-end so omitted and zero/empty values remain distinct;
  nothing fetches unboundedly.
- **Verification status**: each operation in the coverage ledger carries a
  verification status (e.g. `VERIFIED_LIVE_READ`). A method is implemented
  here only against the documented and verified shape; unconfirmed behaviour
  blocks the method instead of being guessed.
