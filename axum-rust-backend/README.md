# axum-rust-backend

Production-grade Axum API template for Rust stable.

## Features
- Layered architecture (`config`, `middleware`, `routes`, `errors`, `observability`, `state`, `types`)
- Typed env/config loading
- Structured logging + request correlation (`requestId`, `traceId`, `spanId`)
- RFC7807-style typed problem details
- Health/readiness/metrics/ping/OpenAPI/docs endpoints
- Rate limiting, security headers, CORS, compression
- Graceful shutdown lifecycle helpers
- Integration + lifecycle tests
- Docker support
- Pre-commit hook baseline

## Quick start

Use Rust 1.85 or later. From this template directory in Bash, export the included development settings before starting the server. The application reads process environment variables.

```bash
set -a
source <(tr -d '\r' < .env.example)
set +a
cargo run --locked
```

Check `http://localhost:3000/health` from another terminal. To customize the defaults, copy `.env.example` to `.env`, edit the copy and substitute `.env` in the command above. Only source a file you trust.

## Checks

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
```

## Endpoints
- `GET /health`
- `GET /ready`
- `GET /metrics`
- `GET /api/v1/ping`
- `GET /openapi.json`
- `GET /docs`

See `DETAILS.md` for full implementation guidance.
