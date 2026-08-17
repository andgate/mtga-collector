# mtga-collector

`mtga-collector` is the Rust service responsible for watching and parsing the
Magic: The Gathering Arena `Player.log`, maintaining current game state, and
exposing that state to local integrations such as `pi-mtga`.

SQLite is the initial persistence implementation. The planned hosted
persistence implementation will write directly to Supabase and replace SQLite.

## Current scaffold

- Pinned stable Rust toolchain with Clippy and rustfmt
- Axum HTTP service bound to loopback only
- `GET /health`
- `GET /v1/state`
- Initial GRE log-line parser
- Initial SQLite schema and migration runner

Log tailing, complete GRE types, state reduction, SSE, and Supabase persistence
will be ported from the existing tracker incrementally.

## Development

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run
```

The service defaults to `127.0.0.1:47831`. Override it with
`MTGA_COLLECTOR_BIND`. Override the SQLite path with
`MTGA_COLLECTOR_DATABASE`.

