# fmp-rs ROADMAP

| Row | Why | Exit / deadline |
|---|---|---|
| Leave chrono | RUSTSEC-2026-0543 (chrono unmaintained, no safe upgrade) is ignored in `deny.toml` until 2026-12-17 | Move timestamps to jiff or time; drop the `deny.toml` ignore when chrono is out of Cargo.lock. DONE 2026-12-04 (0.3.2): jiff (dev-only; no library code used chrono), ignore removed, no renewal. No third-party crate in our tree exposes chrono (`cargo tree -i chrono` listed only fmp-rs) |
