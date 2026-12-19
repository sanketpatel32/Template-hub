# fiber-go-backend

Production-oriented Fiber API template for Go 1.23+.

## Features
- Layered project structure (`cmd`, `internal`, `tests`)
- Typed env config loading
- Structured logs with request/trace correlation
- RFC7807-style errors
- Health/readiness/metrics/docs/openapi endpoints
- Rate limiting, security headers, CORS, compression
- Graceful shutdown + readiness transitions
- Tests, linting, formatting, Docker, pre-commit hooks

## Quick start

Use Go 1.23 or later. From this template directory in Bash, export the included development settings before starting the server. The application reads process environment variables.

```bash
set -a
source <(tr -d '\r' < .env.example)
set +a
go run -mod=readonly ./cmd/api
```

Check `http://localhost:3000/health` from another terminal. To customize the defaults, copy `.env.example` to `.env`, edit the copy and substitute `.env` in the command above. Only source a file you trust.

## Checks

```bash
go mod verify
go test -mod=readonly ./...
```

## Endpoints
- `GET /health`
- `GET /ready`
- `GET /metrics`
- `GET /api/v1/ping`
- `GET /openapi.json`
- `GET /docs`

See [DETAILS.md](./DETAILS.md) for architecture and operations.
