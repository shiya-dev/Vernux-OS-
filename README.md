# Vernux OS

Vernux OS is a proposed Linux-based mobile operating system targeting Android phone hardware.

## Project direction

- **Kernel and low-level hardware integration:** Linux kernel and C.
- **Vernux Core and system services:** Rust.
- **Mobile graphical shell:** C++ with Qt/QML.
- **Application ecosystem:** Linux applications, Android compatibility, and web applications.

The first reference device is the **Infinix X6532**. Its exact hardware identity, firmware, boot chain, kernel support, and recovery path must be verified before any device modification.

**RUSSER is a separate general-purpose web-engine project.** It is not part of Vernux Core; any future integration should use a documented browser/application interface.

## Engineering status

This repository currently establishes the project documentation baseline. The architecture and roadmap are planning decisions, not evidence of a working or bootable operating system. Device-specific details remain unverified until backed by reproducible evidence.

## Start here

Read the [Vernux OS Engineering Handoff](docs/VERNUX_OS_ENGINEERING_HANDOFF.md) for:

- Product definition and approved architecture.
- Hardware feasibility investigation for the Infinix X6532.
- Boot, kernel, core services, shell, and application-layer design.
- Security, updates, recovery, and testing requirements.
- Milestones, open questions, and the first technical-audit assignment.

## Safety rule

Do not unlock, erase, repartition, patch, or flash the reference phone during initial discovery. Establish exact device identity, matching firmware, boot-chain constraints, and a credible recovery path first.

## Contribution approach

Start with evidence collection and repository audit. Label findings as **VERIFIED**, **UNVERIFIED**, **ASSUMED**, **BLOCKED**, or **NOT APPLICABLE**. Significant architecture changes should be recorded as Architecture Decision Records under `docs/decisions/`.
