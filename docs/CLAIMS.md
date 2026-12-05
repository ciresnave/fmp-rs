# README headline claims, and what checks each

Checked 2026-12-04 on `lane/unignore-tests` at `d456c68` (crate 0.4.0 then).
No test here talks to FMP with a live key, so none of them shows that an endpoint works against FMP today.

| README claim | Command or test | Verdict |
|---|---|---|
| "186 API endpoints" | `git grep 'pub async fn' -- src/endpoints \| wc -l` gives 188 | Number not derived from anything. 188 counts methods, not distinct FMP endpoints |
| "all FMP categories" | none | Unchecked |
| "Complete data models with full type safety" | `git grep -E 'Value>' -- src/endpoints` has hits | Not true as worded: some methods return untyped JSON |
| Quotes, company, financials and other listed categories | `cargo test` (wiremock, mostly synthetic bodies) | Shows our request paths and parsing of our own bodies only. See ROADMAP "Probe legacy-shaped paths" |
| "Intelligent caching, smart TTL per endpoint" | `cargo test --lib cache` | TTL table and cache type are tested. Caching is wired only into `ProductionFmpClient` (mock-server tests only). `FmpClient` does not cache |
| "Performance monitoring, metrics and health checks" | none that asserts a success | Only on `ProductionFmpClient`; mock-server tests only |
| "Async/await native" | `cargo test` | Holds |
| "Rich error handling" | `cargo test` | `Error` type exists; the README `match` snippet is not compiled |
| "Comprehensive examples" | `cargo build --examples` | Compile check only |
| Code snippets in README | none | README is not doctested |
| `fmp-rs = "0.1"` in Installation | `Cargo.toml` says 0.5.0 | Stale |
| "Production-ready" | none | Unchecked against live FMP; one defect below is still open |

## `ProductionFmpClient` defects

Items 1 to 3 and `get_quote` are fixed in 0.5.0 (see CHANGELOG; mock server only). Still open: `get_profile`.

Reproduced 2026-12-04 with a temporary wiremock test (not committed):

1. `get_cached` reads the response body as a JSON **string**, so a normal array or object body returns
   `Error::Json` ("invalid type: sequence, expected a string"). Control: a body that is a JSON string parses.
2. When query parameters are given (`get_with_query`, `health_check`), they are sent as the body of a GET
   and no `apikey` is sent. `health_check` returned `Ok(false)` against a server answering 200.
3. `get_quotes_bulk` returned an empty list and sent no request.

Also, from reading the code and not run against FMP: `get_quote` and the profile wrapper request
`quote/{symbol}` and `/profile/{symbol}` on the `/stable` base.
