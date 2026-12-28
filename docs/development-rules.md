# Contributing

This crate is a standalone, unofficial Poster POS Web API SDK. Contributions
are welcome; keep changes small, typed and tested.

- **Adding a method:** follow `docs/adding-a-method.md`. Every new method
  needs contract tests against the local mock server harness in `tests/`
  (route/verb, query/body encoding, success and blocked/error behaviour),
  plus unit tests beside the module (`<module>/tests.rs`), and exactly one
  row flipped in `docs/coverage-ledger.md` in the same change. Operations
  whose behaviour is not documented or verified stay `blocked` - do not guess
  their shape.
- **Test placement:** no test bodies, fixtures or mock servers in production
  files. Private unit tests live in a sibling `tests.rs` loaded via
  `#[cfg(test)] mod tests;`; black-box/integration tests live in `tests/`.
  Shared test-only infrastructure lives in `#[cfg(test)]`-gated
  test-support modules.
- **Code style:** small modules and straightforward functions; separate IO
  adapters from parsing and error mapping. Comments only where useful for the
  code itself (invariants, wire-format quirks, why a check exists).
- **Before submitting:** run `cargo fmt --all`,
  `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --locked` and `cargo doc --no-deps`. CI runs the same gates.
  Use synthetic fixtures and the mock transport only; never commit real
  tokens or live API responses.
