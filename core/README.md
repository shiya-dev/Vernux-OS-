# Vernux Core

Initial Rust service foundation. The current executable exposes a loopback-only health endpoint at `GET /health`.

## Build and run

```sh
cd core
cargo test
cargo run
curl http://127.0.0.1:8787/health
```

This is an early development service, not yet the privileged system manager. Authentication, authorization, service supervision, IPC versioning, sandboxing, and persistent policy are still required before production use. Do not expose this listener beyond loopback.
