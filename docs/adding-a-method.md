# Adding a method

1. Read the operation entry for the official Poster Web API documentation
   and its row in `docs/coverage-ledger.md`. If the behaviour you need is not
   documented/verified, stop: mark it blocked, do not guess.
2. Add typed request/response shapes in a small domain module (e.g.
   `src/menu.rs`), tolerating live field types (strings vs numbers) without
   coercing financial facts silently. Preserve unknown fields instead of
   dropping them.
3. Build the request via `RequestSpec` and the centralized route helpers;
   never hand-assemble URLs or decide routes by domain-name heuristics.
4. Call the executor by whether the contract operation changes server
   state, not by verb family or legacy-vs-REST style. State-changing
   operations - legacy POST mutations AND REST PUT/PATCH/DELETE mutations -
   go through `execute_mutation` (no automatic replay; an undecodable or
   non-null-`response`-less 2xx acknowledgement is `OutcomeUnknown`, and the
   caller must reconcile before any retry). Pure reads (GET, and any
   genuinely read-only REST operation) go through `execute_read`: decode the
   `response` payload; a missing or wrong-shaped payload is
   `InvalidResponse`.
5. Add contract tests in `tests/` through the local mock server harness
   (route/verb, query/body encoding, success and blocked/error behaviour)
   plus unit tests beside the module (`<module>/tests.rs`).
6. Flip exactly that row in `docs/coverage-ledger.md` to `implemented` in
   the same change.

Param structs are `Option`-only by design: builders encode what the caller
sets and never invent defaults, and required-field rules (e.g. a field
mandatory when another flag is 1) are enforced by server validation only.
Do not add client-side required-field rejection; a missing field must be
sent as an absent field so the server's error surfaces verbatim.
