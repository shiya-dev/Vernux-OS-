# Implementation status

Last updated: 2026-12-31

This document separates source implementation from verified runtime behavior.
A component is not considered verified merely because its source file exists.

## Implemented on `implementation/bootstrap`

- Rust Core executable with a loopback-only HTTP listener.
- Read-only `GET /health`, `GET /v1/system/info`, and `GET /v1/system/config` endpoints.
- Common response hardening headers and graceful Ctrl-C shutdown.
- Versioned JSON state store for non-secret preferences, bounded to 64 KiB.
- Persistent local identity store with bounded versioned JSON, Argon2id password hashes and random salts, owner-only file permissions, atomic writes, enrollment/verification library methods, and persistence tests.
- Local `vernux-admin bootstrap <user-id>` first-account command with hidden password prompts, confirmation, cross-process bootstrap locking, and refusal when an account already exists (source added; verification pending).
- Internal in-memory session registry with 256-bit random bearer tokens, SHA-256 token-digest storage, expiry, capacity limits, validation, and revocation.
- Bearer authentication middleware protecting `GET /v1/session/whoami`; rejects missing, malformed, duplicate, expired, and revoked credentials, and exposes only the authenticated user ID to the handler.
- Owner-only state directory/file permissions on Unix and atomic same-directory writes.
- Fail-closed handling for unsupported schemas, invalid state, symlinks, and oversized files.
- Declarative application manifest parser with bounded fields and unit tests.
- JSON Schema for manifest version 1.
- Qt/QML shell bootstrap with an asynchronous Core status client.
- Shell request timeout and strict expected-Core identity check.
- Hardened example systemd unit for a future unprivileged `vernux` account.
- CI jobs for Rust formatting/tests/Clippy, Qt/CMake compilation plus QML startup smoke test, and shell syntax validation for test harnesses.
- Opt-in Android guest ADB integration harness with explicit device selection and temporary resource cleanup.

## Not implemented

- Owner-controlled bootstrap/invitation gate for enrollment; the identity store's enrollment method is currently library-only.
- Login/logout HTTP routes, secure token delivery lifecycle, password-attempt rate limiting, and a complete authorization policy.
- Session issuance is internal only; the executable currently has no mechanism for creating a session.
- HTTP mutation endpoints for system settings.
- Service manager, dependency graph, crash supervision, or update manager.
- App installation, signature verification, executable ownership validation,
  sandboxing, per-app users, namespaces, seccomp, or resource quotas.
- Kernel, initramfs, root filesystem, boot image, compositor, display manager,
  input stack, power manager, telephony, camera, audio, GPU, or modem drivers.
- Android compatibility/runtime integration.
- Verified boot, rollback protection, disk encryption, SELinux policy, or
  production security review.
- Infinix X6532 hardware enablement or a verified device recovery route.

## Verification matrix

| Area | Evidence | State |
|---|---|---|
| Rust formatting/tests/Clippy | Manual EC2 Docker run after commit `f2653607b9636f427c1e53fbf46606d83d785b64` | Passed on the prior identity-store revision: `cargo fmt --check`, all 24 tests, and Clippy with `-D warnings`; bootstrap CLI revision pending re-verification |
| Qt/C++ compilation and QML startup | CI run 52905067523 (prior revision) | Passed on prior revision |
| EC2 container smoke test | Manual EC2 run after commit `03697ecc08b4761722ae51ec2fd53c3a4f35c81b` | Passed: health and system-info endpoints; loopback listener; no capabilities; read-only root filesystem |
| Cuttlefish TCP reverse transport | Guest connected to host listener; payload was empty | Partially verified; HTTP integration unresolved |
| Android guest API harness | Source prepared; full API request not yet verified | Pending |
| ARM32 build | Not configured | Not tested |
| X6532 hardware/recovery | No validated evidence | Blocked |

## Release gate

Do not call this a bootable OS or install it on a physical phone. Before any
EC2/Cuttlefish test, first require a clean CI run for the same commit and review
the service/API boundary. Before any X6532 boot attempt, require exact firmware
provenance, board and boot-chain evidence, matching kernel/device-tree sources,
and an independently credible recovery path.
