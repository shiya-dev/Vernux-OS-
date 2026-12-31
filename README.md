# Vernux OS

Vernux is an independent Linux-based mobile operating system project.

## Approved architecture

- **Linux kernel and hardware integration:** C and the Linux kernel.
- **Vernux Core:** Rust system services.
- **Mobile shell:** C++ and Qt/QML.
- **Applications:** native Linux apps, Android compatibility, and web apps as separate execution environments.
- **RUSSER:** a separate browser-engine project; integration must use a stable application/browser API.

## Current implementation status

This repository is under active implementation. The Rust Core and Qt/QML shell are early development foundations, not a complete or bootable operating system. They do not establish Infinix X6532 hardware support.

## Build the development components

### Rust Core

```sh
cd core
cargo test
cargo run
```

The current service listens only on loopback at `127.0.0.1:8787`.

### Qt/QML shell

Requires Qt 6.5+, CMake 3.21+, and a C++17 compiler.

```sh
cmake -S shell -B build/shell
cmake --build build/shell
```

## Hardware safety

The initial reference device is Infinix X6532. Do not unlock, erase, repartition, patch, or flash it until exact hardware identity, matching firmware, boot-chain constraints, and a credible recovery path are verified.

See [Engineering Handoff](docs/VERNUX_OS_ENGINEERING_HANDOFF.md) for the architecture, feasibility gates, and roadmap.
