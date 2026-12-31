# Vernux Core development API

**Status:** experimental, loopback-only, non-privileged.

## Listener

The development binary binds to `127.0.0.1:8787` only. Do not change this to
`0.0.0.0` or expose it through a reverse proxy. Authentication and
authorization are not implemented yet.

## Endpoints

### `GET /health`

Returns a small health document:

```json
{
  "name": "Vernux Core",
  "version": "0.1.0",
  "status": "ok"
}
```

### `GET /v1/system/info`

Returns build and capability metadata. The response explicitly reports
`privileged_operations_enabled: false`. It does not expose host secrets,
filesystem paths, process data, or hardware identifiers.

## Response protections

All responses currently include:

- `Cache-Control: no-store`
- `X-Content-Type-Options: nosniff`
- `X-Frame-Options: DENY`
- `Referrer-Policy: no-referrer`
- `Cross-Origin-Resource-Policy: same-origin`
- A restrictive `Content-Security-Policy`

These headers are defense-in-depth, not a replacement for authentication.

## Application manifests

The Core library exposes a parser and validator for declarative application
metadata. It validates identifier syntax, display metadata, absolute
executable paths, and bounded argument lists. Arguments remain a vector;
they are never interpreted as a shell command.

**Important:** validation is not execution authorization. There is no app
launcher, sandbox, signature verifier, package installer, or per-app identity
in this version. Do not treat a valid manifest as trusted software.

## Development checks

From `core/`:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run
```

In another terminal:

```sh
curl --fail --silent http://127.0.0.1:8787/health
curl --fail --silent http://127.0.0.1:8787/v1/system/info
```

The CI workflow runs formatting, Clippy, and tests on Linux. A green CI run
must be observed before calling this component verified.
