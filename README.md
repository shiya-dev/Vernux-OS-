# Vernux OS

Vernux is an independent Linux-based mobile operating system project.

## Approved architecture

- **Linux kernel and hardware integration:** C and the Linux kernel.
- **Vernux Core:** Rust system services.
- **Mobile shell:** C++ and Qt/QML.
- **Applications:** native Linux apps, Android compatibility, and web apps as separate execution environments.
- **RUSSER:** a separate browser-engine project; integration must use a stable application/browser API.

## Current implementation status

This branch contains an early, non-privileged Core service and a Qt/QML shell bootstrap. The Core provides read-only health, system identity, and persistent system-preference APIs. Its versioned JSON state store uses bounded input, owner-only Unix permissions, and atomic file replacement. The application manifest validator remains declarative; it is not an app launcher or sandbox.

**This is not yet a complete, installable, or bootable OS.** Authentication, authorization, HTTP settings mutation, service supervision, package installation/signature verification, per-app isolation, Android runtime integration, compositor/session management, root filesystem construction, and device-specific kernel/driver support remain unfinished. CI must pass for the current revision before it is considered build-verified.

## Build the development components

### Rust Core

```sh
cd core
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run
```

The development API listens only on loopback at `127.0.0.1:8787`.

- `GET /health`
- `GET /v1/system/info`
- `GET /v1/system/config`

See [Core API and trust boundaries](docs/CORE_API.md).

### State storage

The Core uses `VERNUX_STATE_DIR` when set, otherwise `$XDG_STATE_HOME/vernux`, then `$HOME/.local/state/vernux`. The first run creates default preferences. The state file is versioned, limited to 64 KiB, and atomically replaced. Unsupported or malformed state causes startup to fail rather than silently resetting user data.

### EC2 development smoke test

On the prepared Linux x86_64 EC2 host with Docker installed:

```sh
git checkout implementation/bootstrap
git pull --ff-only
bash scripts/test-ec2.sh
```

This runs Core in a restricted, temporary container and checks its loopback API. See [EC2 testing](docs/EC2_TESTING.md). It does not modify Cuttlefish or Android.

### Android guest integration test (opt-in)

After reviewing the exact ADB target with `adb devices -l`, run:

```sh
bash scripts/test-android-adb.sh --serial YOUR_ADB_SERIAL --confirm
```

It starts a restricted temporary Core container, creates one temporary ADB reverse mapping, checks the read-only API from the selected guest, and cleans up both resources. It does not install an APK or modify the Android guest. See [Android ADB testing](docs/ANDROID_ADB_TESTING.md).

### Qt/QML shell

Requires Qt 6.5+, CMake 3.21+, and a C++17 compiler.

```sh
cmake -S shell -B build/shell
cmake --build build/shell
```

## Hardware safety

The initial reference device is Infinix X6532. Do not unlock, erase, repartition, patch, or flash it until exact hardware identity, matching firmware, boot-chain constraints, and a credible recovery path are verified. An x86_64 Cuttlefish test device cannot prove MT6768/ARM32 hardware compatibility.

See [Engineering Handoff](docs/VERNUX_OS_ENGINEERING_HANDOFF.md) for the architecture, feasibility gates, and roadmap.
