# Error model

`PosterError` distinguishes four outcomes, plus a mutation-specific state:

- `Blocked` - the operation is blocked by design (e.g. not yet landed, or an
  unsafe base URL). Nothing was sent.
- `Transport` - no usable HTTP response arrived (connect failure, timeout,
  reset). The message is sanitized: query strings and the token are stripped.
- `Http { status, code, message }` - Poster answered with a rejection. This
  covers flat HTTP-200 `{error:<int>, message}` envelopes, string
  `{error:<string>}` envelopes, nested HTTP-200
  `{error:{code,message}}` (codes 10/11/20), and non-2xx bodies such as
  404 `{"name":"not_found"}` or 405 fixtures. Status and upstream code are
  preserved when available.
- `InvalidResponse` - a 2xx (or error-shaped) body that does not match the
  expected shape: non-JSON, non-object, missing `response` array, malformed
  error envelope. Malformed error envelopes never fall through to success.
- `OutcomeUnknown { operation }` - a mutation was dispatched but its
  response was lost (transport failure). The request may have been applied;
  reconcile by reading before any retry. Mutations are never auto-replayed.

Success requires both an acceptable HTTP status and the expected response
shape. Query strings, raw URLs/bodies and unsanitized provider errors must
never appear in diagnostics or evidence: transport errors are cut at the
query string and every surfaced message passes through token redaction
(`token=***`).

## Reads vs mutations: HTTP-200 error envelopes

The same wire shape is classified differently by path, by design.

- **Reads (`execute_read`)**: an HTTP-200 `{error: <int|string|object>}`
envelope is a *known rejection* — `parse_envelope` returns
  `PosterError::Http { status: 200, code, message }` with the upstream code
  preserved. Reads retry only on transport failures, HTTP 429 and 5xx (up
  to the configured read-retry budget); a decoded error envelope is fatal
  and returned as-is. A well-formed non-error payload still has to decode
  through the domain parser; a malformed shape is `InvalidResponse`.
- **Mutations (`execute_mutation`)**: the request is issued exactly once.
  Only a strict Poster error envelope on HTTP 4xx (except 408) proves
  rejection and surfaces as `Http`. An HTTP-200 error envelope, any
  3xx/408/5xx response, a truncated or invalid ack, and any transport
  failure are all reported as `OutcomeUnknown` — the write may have been
  applied. Domain ack parsers likewise return `OutcomeUnknown` for an
  undecodable 2xx ack rather than guessing. Reconcile by reading before
  any retry; mutations are never auto-replayed.

This split is pinned by contract tests (e.g. HTTP-200 flat error envelopes
on every mutation yield `OutcomeUnknown`, while reads surface `Http`).
