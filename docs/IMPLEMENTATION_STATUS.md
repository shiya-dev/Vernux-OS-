# Implementation status

Last updated: 2026-12-31

This document separates source implementation from verified runtime behavior.
A component is not considered verified merely because its source file exists.

## Implemented on `implementation/bootstrap`

- Rust Core executable with a loopback-only HTTP listener.
- Read-only `GET /health` and `GET /v1/system/info` endpoints.
- Common response hardening headers and graceful Ctrl-C shutdown.
- Declarative application manifest parser with bounded fields and unit tests.
- JSON Schema for manifest version 1.
- Qt/QML shell bootstrap with an asynchronous Core status client.
- Shell request timeout and strict expected-Core identity check.
- Hardened example systemd unit for a future unprivileged `vernux` account.
- CI jobs for Rust formatting/tests/Clippy and Qt/CMake compilation plus QML startup smoke test.

## Not implemented

- Authentication, authorization, user/session identity, or secure token lifecycle.
- Persistent settings/state database and atomic state migration.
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
| Rust formatting | GitHub Actions | Awaiting current run |
| Rust unit tests | GitHub Actions | Awaiting current run |
| Rust Clippy | GitHub Actions | Awaiting current run |
| Qt/C++ compilation | GitHub Actions | Earlier bootstrap passed; current shell change pending |
| QML startup | Offscreen smoke test | Pending |
| Cuttlefish runtime | Not run | Not tested |
| ARM32 build | Not configured | Not tested |
| X6532 hardware/recovery | No validated evidence | Blocked |

## Release gate

Do not call this a bootable OS or install it on a physical phone. Before any
EC2/Cuttlefish test, first require a clean CI run for the same commit and review
the service/API boundary. Before any X6532 boot attempt, require exact firmware
provenance, board and boot-chain evidence, matching kernel/device-tree sources,
and an independently credible recovery path.
