# fmp-rs ROADMAP

| Row | Why | Exit / deadline |
|---|---|---|
| Leave chrono | RUSTSEC-2026-0543 (chrono unmaintained, no safe upgrade) is ignored in `deny.toml` until 2026-12-17 | Move timestamps to jiff or time; drop the `deny.toml` ignore when chrono is out of Cargo.lock. DONE 2026-12-04 (0.3.2): jiff (dev-only; no library code used chrono), ignore removed, no renewal. No third-party crate in our tree exposes chrono (`cargo tree -i chrono` listed only fmp-rs) |
| Probe legacy-shaped paths | Some endpoints (forex, commodities; others unchecked) still call `/quote/{symbol}`, `/historical-price-full/` and `/symbol/available-...` on the `/stable` base, and #16 found legacy routes dead. Their SYNTHETIC wiremock tests pin the current path and do not show it works. Also `get_index_constituents` requests `/{symbol}_constituent` while its doc and `examples/indexes.rs` pass `^GSPC`/`^DJI` (not names such as `sp500`); not verified | BLOCKED on an FMP API key (pm-platform asked pm). Probe each path with `examples/stable_probe.rs`, move the dead ones to their `/stable` replacements, record fixtures |
