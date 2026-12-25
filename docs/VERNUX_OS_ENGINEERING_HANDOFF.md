# Vernux OS — Engineering Handoff

**Document status:** Architecture and planning baseline  
**Revision:** 1.0  
**Prepared:** 2026-12-26  
**Reference device:** Infinix X6532 (exact hardware identity not yet verified)  
**Project repository:** https://github.com/shiya-dev/Vernux-OS-

> **Important status notice:** This document records the agreed direction and defines an engineering investigation plan. It does not claim that Vernux OS currently boots, that device support exists, or that any hardware-specific procedure has been validated. Treat every device-specific statement as unverified until supported by evidence collected from the exact handset and firmware build.

---

## 1. Executive summary

Vernux OS is a Linux-based operating system intended to run on Android phones. The project aims to provide a coherent mobile operating-system experience with its own system services and graphical shell, while retaining access to a broad application ecosystem.

The current approved technology direction is:

| Area | Selected technology | Responsibility |
|---|---|---|
| Kernel and low-level hardware integration | Linux kernel, C | Hardware enablement, kernel drivers, device interfaces |
| Vernux Core and system services | Rust | Privileged services, policy, lifecycle, IPC, system APIs |
| Mobile graphical shell | C++ with Qt/QML | Launcher, panels, settings, navigation, system UI |
| Application ecosystem | Linux apps, Android compatibility, web apps | Application availability through defined compatibility layers |

The first reference device is the **Infinix X6532**. Its exact board identity, chipset, firmware, boot chain, partition layout, kernel source availability, device tree, proprietary vendor components, and recovery options remain unverified. The first engineering milestone is therefore a safe feasibility and bootability investigation—not flashing.

**RUSSER is a separate project.** It is intended as a general-purpose web engine that other operating systems may use as an alternative to Chromium. It must not be treated as a Vernux Core subsystem. Any future Vernux integration should occur through a documented browser/application boundary.

### 1.1 What success means

A credible first success is a reproducible, documented, recoverable boot of a minimal Vernux-controlled userspace on the reference device, with verified display, input, storage, and diagnostic access. A polished daily-driver OS is a much later milestone.

### 1.2 Current project maturity

The information available establishes product intent and technology choices. It does not establish implementation maturity. Unless the repository or device evidence proves otherwise, classify implementation as **not yet verified**.

---

## 2. Product definition

### 2.1 Product statement

Vernux OS is a mobile Linux operating system designed for Android-phone hardware. It should provide:

- A maintainable Linux-based platform.
- A Rust-based system-service layer.
- A native mobile shell implemented with Qt/QML and C++.
- A documented application model supporting native Linux software, Android compatibility where technically feasible, and web applications.
- A security model that clearly separates privileged system components from ordinary applications.
- Reproducible builds, verifiable releases, and a recoverable update strategy.

### 2.2 Non-goals for the first milestone

The initial engineering phase should not attempt to deliver all of the following at once:

- Full support for every Android handset.
- Complete Android application compatibility.
- A production app store.
- A complete replacement for every Android vendor service.
- A polished desktop convergence mode.
- A custom kernel written from scratch.
- A new browser engine inside Vernux Core.
- Device flashing before a recovery path and exact hardware identity are established.

### 2.3 Product principles

1. **Evidence before assumptions.** Hardware facts must come from the exact device and firmware.
2. **Recoverability before experimentation.** No destructive device operation without a tested recovery plan.
3. **Small vertical milestones.** Prove one boot-to-visible-output path before expanding scope.
4. **Explicit privilege boundaries.** UI applications must not receive unrestricted system privileges.
5. **Reproducibility.** Builds and releases must identify source revisions, toolchains, configuration, and artifacts.
6. **Modularity without speculative frameworks.** Add abstractions only when a real interface or use case requires them.
7. **Upstream-first.** Prefer maintained Linux, Rust, Qt, and compatibility projects over unnecessary forks.

---

## 3. Decision register

The following decisions are currently approved project direction, not proof of implementation.

| ID | Decision | Status | Notes |
|---|---|---|---|
| DEC-001 | Vernux OS is a Linux-based phone OS | Approved | Android-phone target |
| DEC-002 | First reference device is Infinix X6532 | Approved target | Exact board identity still requires verification |
| DEC-003 | C for kernel and low-level integration | Approved | Use Linux kernel and appropriate upstream/vendor sources |
| DEC-004 | Rust for Vernux Core and system services | Approved | Define IPC and privilege boundaries before service proliferation |
| DEC-005 | C++/Qt/QML for graphical shell | Approved | Keep shell separate from privileged core |
| DEC-006 | Support Linux, Android-compatible, and web application paths | Product direction | Feasibility and implementation are separate workstreams |
| DEC-007 | RUSSER remains a separate project | Approved boundary | Integrate only through a stable browser/application interface |

Any change to these decisions should be recorded in an Architecture Decision Record (ADR) under `docs/decisions/`.

---

## 4. Proposed system architecture

### 4.1 Logical layers

```text
+--------------------------------------------------------------+
|                    Applications / User Space                  |
|        Linux apps | Android compatibility | Web apps          |
+-------------------------------+------------------------------+
                                |
                     Application-facing APIs
                                |
+-------------------------------v------------------------------+
|                    Vernux Mobile Shell                        |
|                 C++ / Qt / QML                                |
| Launcher | Navigation | Settings | Notifications | Panels    |
+-------------------------------+------------------------------+
                                |
                      Narrow system API / IPC
                                |
+-------------------------------v------------------------------+
|                       Vernux Core                              |
|                         Rust                                   |
| Session | Settings | Device policy | Update | Service manager |
| Permissions | Connectivity coordination | System interfaces  |
+-------------------------------+------------------------------+
                                |
                 Linux interfaces / device services
                                |
+-------------------------------v------------------------------+
|                    Linux Platform Layer                        |
| Kernel | Drivers | Device tree | Init | Firmware | HAL bridges |
+-------------------------------+------------------------------+
                                |
+-------------------------------v------------------------------+
|                    Infinix X6532 Hardware                      |
+--------------------------------------------------------------+
```

This is a logical architecture, not a claim that these components already exist.

### 4.2 Component responsibilities

**Linux kernel and platform layer**
- Use a suitable Linux kernel baseline after identifying the device's actual kernel lineage.
- Enable or adapt required drivers and device-tree descriptions.
- Handle memory, scheduling, storage, display, input, power, and hardware interfaces.
- Keep device-specific patches isolated and documented.
- Avoid copying opaque vendor components without understanding their provenance and licensing.

**Vernux Core**
- Own system policy and privileged operations.
- Expose narrow, versioned interfaces to the shell and applications.
- Manage service lifecycle and configuration.
- Coordinate updates and system state.
- Validate caller identity and permissions at every privileged boundary.
- Avoid becoming a monolithic daemon; split services only when isolation or independent lifecycle provides a concrete benefit.

**Graphical shell**
- Render the user-facing mobile environment.
- Request system operations through documented IPC/API calls.
- Remain restartable without requiring a kernel restart.
- Avoid direct access to privileged device nodes except through explicitly designed interfaces.
- Keep UI state and business logic testable.

**Application compatibility**
- Treat each application class as a distinct execution and security problem.
- Do not claim Android compatibility merely because the target hardware originally ran Android.
- Document required runtime, graphics, binder, permission, filesystem, and service compatibility.
- Make unsupported capabilities visible rather than silently pretending they work.

---

## 5. Hardware feasibility: Infinix X6532

This is the highest-priority investigation area.

### 5.1 Facts that must be established

Do not infer these from a marketing name, a similar phone, or a generic product listing.

| Item | Required evidence | Current status |
|---|---|---|
| Exact model and regional variant | Device label, system properties, regulatory identifiers | Unverified |
| SoC and board/platform identifier | Trusted device diagnostics, boot logs, firmware metadata | Unverified |
| CPU architecture and ABI | Runtime/device evidence | Unverified |
| GPU and display controller | Kernel logs, device tree, vendor documentation | Unverified |
| RAM and storage configuration | Device diagnostics and partition metadata | Unverified |
| Bootloader state and unlock policy | Official device state and documented procedure | Unverified |
| Boot chain and verified-boot behavior | Firmware analysis and reliable documentation | Unverified |
| Partition table and slot layout | Read-only partition metadata | Unverified |
| Stock firmware availability | Exact model/region/build package and integrity checks | Unverified |
| Kernel source availability | Manufacturer source release or identifiable upstream lineage | Unverified |
| Device tree and kernel configuration | Matching source package or extracted, validated artifacts | Unverified |
| Vendor blobs and firmware | Exact-build provenance, compatibility, licensing | Unverified |
| Recovery path | Demonstrated recovery procedure and verified stock images | Unverified |

### 5.2 Safe discovery rules

The first phase is read-only wherever possible.

- Record the exact model, build fingerprint, Android version, security patch level, and region.
- Collect device properties and boot/kernel logs using non-destructive diagnostic methods.
- Identify the chipset and board using multiple independent indicators.
- Locate official firmware for the exact variant and build family.
- Determine whether a bootloader unlock is officially supported and what it changes.
- Identify whether the device uses A/B slots, dynamic partitions, verified boot, encryption, or other relevant mechanisms.
- Find a documented recovery mode and establish whether stock firmware can restore the device.
- Preserve all collected evidence with dates, source URLs, hashes, and notes.

**Do not unlock, erase, repartition, patch, or flash the handset during this discovery phase.** Do not execute commands copied from guides for a different model. A recovery package is not considered usable merely because its filename appears to match.

### 5.3 Feasibility gates

Proceed only when each gate has evidence.

- **Gate A — Identity:** exact model, board, SoC, and firmware family are established.
- **Gate B — Source:** a viable kernel/device-support path is identified and licensing is understood.
- **Gate C — Boot chain:** the boot image format, bootloader constraints, and verified-boot behavior are understood.
- **Gate D — Recovery:** exact stock firmware and a credible recovery method are available.
- **Gate E — Minimal boot:** a non-destructive test strategy and minimal boot target are reviewed.

If a gate fails, document the blocker and alternatives. Do not bypass the gate by guessing.

---

## 6. Boot and startup design

The eventual boot flow will depend on the device's real boot chain. The following is a conceptual target only:

1. Device boot ROM and vendor boot stages execute.
2. Bootloader validates and loads the selected boot components according to device policy.
3. Linux kernel initializes memory, scheduler, buses, and core drivers.
4. Early userspace mounts or discovers required system resources.
5. The init/service layer starts essential platform services.
6. Vernux Core starts required system daemons.
7. Display and input services become available.
8. The graphical shell starts the user session.
9. Application services become available according to policy.

Do not assume that Android's boot image structure maps directly to a generic Linux distribution. Inspect the exact device format and vendor modifications first.

### 6.1 First boot target

The first target should be deliberately small:

- Kernel reaches a stable userspace.
- Diagnostic console or log capture is available.
- Storage can be inspected without damaging user data.
- Display output is demonstrated if the driver path permits it.
- Input is demonstrated if the driver path permits it.
- Reboot and recovery behavior are documented.

A full launcher, telephony, camera, and Android compatibility are not prerequisites for this milestone.

---

## 7. Kernel and device enablement

### 7.1 Kernel strategy

Prefer the closest maintainable upstream or vendor-supported kernel lineage. Determine:

- Kernel version and patch level used by the stock firmware.
- Whether the manufacturer publishes source for the exact model.
- Whether the source corresponds to the shipped binary.
- Required vendor patches and out-of-tree drivers.
- Device-tree source and build process.
- Firmware dependencies and licensing obligations.
- Whether a newer kernel is realistically supportable.

Do not select a kernel version solely because it is newer. A usable device-support baseline is more important than an arbitrary version target.

### 7.2 Driver priority

Prioritize in this order, adjusting to actual boot dependencies:

1. Boot-critical storage and filesystem access.
2. Serial/logging or another reliable diagnostic path.
3. Memory and interrupt stability.
4. Display pipeline.
5. Touch/input.
6. USB and charging/power management.
7. Wi-Fi and Bluetooth.
8. Audio.
9. Sensors and location.
10. Camera and advanced power optimization.

Track every driver as upstream, vendor-provided, adapted, missing, or unverified.

### 7.3 Kernel configuration

Keep configuration reproducible. Store the source revision, defconfig, fragment files, patch series, compiler version, and build command. Never commit private signing keys, proprietary firmware packages, or blobs unless redistribution rights are confirmed.

---

## 8. Vernux Core (Rust)

### 8.1 Responsibilities

Vernux Core is the trusted userspace foundation. Its initial responsibilities should be limited to functions the first bootable system actually needs.

Potential service boundaries include:

- Session and user-state coordination.
- System configuration.
- Permission and policy enforcement.
- Device-state aggregation.
- Update orchestration.
- Service lifecycle coordination.
- A stable IPC/API boundary for the shell.

These are candidate responsibilities, not a requirement to create one daemon per bullet.

### 8.2 Engineering requirements

- Use explicit error types and structured logs.
- Validate all IPC input.
- Authenticate clients and authorize operations.
- Keep privileged operations small and auditable.
- Avoid shelling out for core functionality when a stable library or system interface exists.
- Define API versioning and compatibility rules.
- Ensure service crashes are observable and recoverable.
- Keep secrets out of logs and crash reports.

### 8.3 IPC design

Choose IPC after evaluating the actual target environment. The decision record should cover:
- Local transport and discovery.
- Peer authentication.
- Authorization model.
- Serialization format.
- API version negotiation.
- Timeout and cancellation behavior.
- Service restart and reconnection behavior.
- Resource limits and denial-of-service resistance.

Do not create a custom protocol unless existing platform mechanisms are unsuitable.

---

## 9. Mobile shell (C++ / Qt / QML)

### 9.1 Initial shell scope

The first shell milestone should include:
- A launchable home surface.
- Basic navigation.
- Status information needed for the device.
- A settings entry point.
- A way to launch a test application.
- Clear error states when system services are unavailable.

Later features may include notifications, quick settings, lock screen, app overview, accessibility controls, and richer window management.

### 9.2 Separation of concerns

- QML should describe presentation and interaction.
- C++ should implement reusable native components and performance-sensitive integration.
- Privileged operations should go through Vernux Core interfaces.
- UI code should not duplicate system policy.
- Shell restart should not corrupt system state.

### 9.3 Quality requirements

Test different display densities, orientation changes, touch targets, text scaling, keyboard behavior, accessibility, animation performance, and memory use. Keep animations optional and avoid blocking the main UI thread with system operations.

---

## 10. Application ecosystem

Vernux's application goal has three tracks. They must be evaluated independently.

### 10.1 Native Linux applications

Define:
- Target architecture and ABI.
- Package format and repository metadata.
- Runtime/library compatibility policy.
- Application permissions and filesystem access.
- Graphics and audio integration.
- Update and rollback behavior.

A small, signed, reproducible package repository is preferable to an ambitious app store with no trust model.

### 10.2 Android application compatibility

Android compatibility is a major engineering workstream, not a simple launcher feature. Investigate maintained compatibility approaches and their requirements, including:
- Binder and related kernel/userspace interfaces.
- Android runtime and framework components.
- Graphics and media integration.
- Permission and identity mapping.
- Hardware abstraction dependencies.
- App lifecycle and notifications.
- Google service dependencies and legal constraints.

Do not promise universal APK support. Publish a compatibility matrix based on tested applications and features.

### 10.3 Web applications

Web applications should run through a clearly defined browser runtime. RUSSER may eventually provide this capability if its API, security model, standards support, and maturity meet the requirements.

Web apps must be sandboxed and must not receive broad system access merely because they are packaged as applications.

---

## 11. RUSSER boundary

RUSSER is a separate general-purpose web engine intended to give operating systems an alternative to Chromium.

### 11.1 Separation requirements

- RUSSER owns its engine internals, rendering architecture, standards implementation, and browser security model.
- Vernux owns OS-level application lifecycle, permissions, windowing integration, and system services.
- Integration occurs through a documented embedding or application interface.
- Vernux Core must not depend on RUSSER internals.
- RUSSER should remain usable by other operating systems without requiring Vernux components.

### 11.2 Integration acceptance criteria

Before using RUSSER as a default runtime, verify:
- A stable embedding/API contract.
- Process and sandbox boundaries.
- GPU and display integration.
- Input, accessibility, audio, and media behavior.
- Update and vulnerability-response process.
- Standards and web-platform compatibility.
- Resource usage on target hardware.

Do not describe RUSSER as production-ready unless test results and release evidence support that claim.

---

## 12. Security model

Security must be designed before broad application support.

### 12.1 Trust boundaries

- Kernel and boot chain.
- Privileged system services.
- Graphical shell.
- Native applications.
- Android compatibility environment.
- Web application runtime.
- Update and package infrastructure.

Each boundary needs explicit identity, permissions, and communication rules.

### 12.2 Minimum requirements

- Least privilege for services and applications.
- Authenticated and authorized IPC.
- Signed update artifacts and verified metadata.
- Secure handling of credentials and tokens.
- No secrets committed to Git.
- Dependency and license tracking.
- Reproducible build inputs where practical.
- Security issue reporting and patch process.
- Logs that are useful without exposing sensitive data.

### 12.3 Threat-model questions

Document answers for:
- What happens if an ordinary app is compromised?
- Can the shell invoke privileged operations directly?
- How are service identities authenticated?
- Can an app read another app's private data?
- How are updates authenticated and rolled back safely?
- What happens if an update is interrupted?
- Which device security features remain enabled?
- What vendor components must be trusted?

---

## 13. Updates, recovery, and reliability

A phone OS must have a credible way to recover from failed updates and startup failures.

Design requirements:
- Identify whether the device supports slots or another safe update mechanism.
- Do not assume A/B updates exist.
- Verify update signatures before installation.
- Validate package compatibility with exact device identity.
- Preserve user data unless a documented migration requires otherwise.
- Provide an interrupted-update recovery strategy.
- Keep a known-good boot path where device architecture permits.
- Document recovery procedures before distributing images.

The first development images should be clearly marked experimental and should not be advertised as suitable for daily use.

---

## 14. Proposed repository organization

Adapt this layout to the repository's actual state; do not move existing code simply to match the proposal.

```text
Vernux-OS-/
├── README.md
├── LICENSES/
├── docs/
│   ├── architecture/
│   ├── decisions/
│   ├── device/
│   │   └── x6532/
│   ├── security/
│   ├── testing/
│   └── release/
├── build/
│   ├── toolchains/
│   ├── scripts/
│   └── images/
├── kernel/
│   ├── source-reference.md
│   ├── config/
│   ├── patches/
│   └── device-tree/
├── platform/
│   ├── init/
│   ├── device/
│   ├── networking/
│   └── graphics/
├── core/
│   ├── daemon/
│   ├── services/
│   ├── ipc/
│   └── api/
├── shell/
│   ├── app/
│   ├── qml/
│   ├── components/
│   └── tests/
├── compatibility/
│   ├── android/
│   └── web/
├── apps/
├── packaging/
├── security/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── device/
│   └── performance/
└── tools/
```

Do not create empty directories merely to make the tree look complete. Add a directory when a real component or documented artifact is ready.

---

## 15. Build and development workflow

### 15.1 Build provenance

Every build record should capture:
- Source repository and commit SHA.
- Branch and dirty/clean working-tree state.
- Kernel and userspace source revisions.
- Compiler and toolchain versions.
- Build configuration and environment.
- Artifact names, sizes, and SHA-256 hashes.
- Build logs and test results.

### 15.2 Development environments

Use a reproducible Linux build environment. Document host distribution, required packages, storage requirements, cross-compilation toolchains, and supported build commands. Do not assume that a developer's phone can perform the full build.

### 15.3 Source hygiene

- Keep generated build output out of source control unless it is a deliberate release artifact.
- Pin dependencies where appropriate.
- Record licenses and notices.
- Never commit access tokens, private keys, personal data, or device dumps containing secrets.
- Use pull requests for non-trivial changes.
- Require review for boot, partition, security, and update changes.

---

## 16. Verification and acceptance criteria

### 16.1 Repository-level checks

- Documented build instructions work from a clean environment.
- Source formatting and static checks pass.
- Unit tests run deterministically.
- Dependency and license inventory is available.
- Build artifacts can be traced to a commit.

### 16.2 Device-level checks

For each test, record exact device variant, firmware build, test method, result, logs, and known limitations.

| Capability | Acceptance evidence |
|---|---|
| Boot | Repeated successful boot to target userspace |
| Diagnostics | Logs accessible after successful and failed startup |
| Storage | Correct partitions mounted without data corruption |
| Display | Stable output at expected resolution/orientation |
| Touch | Correct input mapping and no unexplained events |
| USB | Stable connection and documented device modes |
| Wi-Fi | Connect, disconnect, reconnect, and suspend/resume tests |
| Audio | Playback, capture, routing, and volume tests |
| Power | Suspend, resume, charging, and thermal observations |
| Update | Authenticated update and documented recovery test |

Do not mark a capability supported based on a single unrepeatable demonstration.

### 16.3 Compatibility tests

Maintain separate matrices for:
- Native Linux applications.
- Android applications and required framework features.
- Web standards and RUSSER integration.
- Hardware features and vendor dependencies.

---

## 17. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Wrong device or board identification | Potentially unusable images or device damage | Verify exact identity from multiple sources |
| No usable kernel source/device tree | Blocks or greatly increases hardware enablement | Investigate source availability before implementation |
| Locked or restrictive boot chain | May prevent custom boot | Research official policy and alternatives; do not bypass safeguards |
| No reliable stock recovery | High recovery risk | Establish recovery evidence before any modification |
| Proprietary vendor dependencies | Missing hardware functionality | Inventory dependencies and licenses early |
| Android compatibility scope | Large schedule and maintenance burden | Treat as separate staged workstream |
| GPU/display driver gaps | No usable graphical shell | Prioritize display feasibility and fallback diagnostics |
| Unclear IPC/security boundaries | Privilege escalation risk | Threat-model and document API boundaries |
| Unreproducible builds | Difficult debugging and releases | Record toolchains, revisions, hashes, and logs |
| RUSSER maturity assumptions | Integration and security risk | Require independent acceptance evidence |

---

## 18. Milestones and execution plan

### Phase 0 — Repository and evidence audit

**Goal:** Establish what exists and what is known.

Deliverables:
- Repository inventory: branches, commits, files, languages, build systems.
- Existing code and artifact status.
- Exact device identity evidence.
- Firmware and boot-chain research log.
- Kernel/vendor source availability report.
- License and redistribution notes.
- Risk register and unresolved questions.

**Exit condition:** A reviewer can distinguish implemented work from proposals and can identify the main blockers.

### Phase 1 — Device feasibility

**Goal:** Determine whether a safe boot experiment is technically viable.

Deliverables:
- Verified hardware/firmware profile.
- Boot image and partition architecture report.
- Kernel lineage and source assessment.
- Recovery feasibility report.
- Minimal boot plan with explicit risk review.

**Exit condition:** Gates A–E in Section 5 are satisfied or a documented no-go decision is made.

### Phase 2 — Minimal platform boot

**Goal:** Boot a minimal system with diagnostics.

Deliverables:
- Reproducible kernel/platform build.
- Minimal userspace/init configuration.
- Boot and recovery logs.
- Stable diagnostic access.
- Known-good test procedure.

**Exit condition:** Repeatable boot with no unexplained critical failures.

### Phase 3 — Core services

**Goal:** Introduce the smallest useful Rust system-service layer.

Deliverables:
- Service lifecycle.
- Authenticated local IPC.
- Configuration/state service.
- Structured logging and failure handling.
- Unit and integration tests.

**Exit condition:** Services restart safely and expose documented APIs.

### Phase 4 — Graphical shell

**Goal:** Launch a usable native mobile shell.

Deliverables:
- Qt/QML shell.
- Basic navigation and settings.
- Display/input integration.
- Shell-to-core API integration.
- UI performance and accessibility checks.

**Exit condition:** A user can interact with the minimal system without relying on development-only controls.

### Phase 5 — Connectivity and device features

**Goal:** Bring up hardware capabilities in priority order.

Deliverables:
- USB, networking, audio, sensors, and power support as feasible.
- Feature test matrix.
- Driver provenance and known limitations.

### Phase 6 — Application ecosystem

**Goal:** Establish a secure native app path, then evaluate Android and web compatibility.

Deliverables:
- Package and permission model.
- Native Linux app tests.
- Android compatibility feasibility and matrix.
- Web runtime integration assessment.
- RUSSER interface evaluation.

### Phase 7 — Experimental release

**Goal:** Publish a traceable, recoverable developer build.

Deliverables:
- Release notes and known issues.
- Artifact hashes and signatures.
- Installation prerequisites and recovery notes.
- Test report.
- Explicit warning that experimental builds may be unsuitable for daily use.

---

## 19. First assignment for the technical auditor

The first contributor should not begin by writing a large amount of OS code. Complete this audit in order:

1. Clone the repository and inspect all branches, tags, commits, and tracked files.
2. Identify the current default branch and determine whether any implementation already exists.
3. Inventory languages, build systems, dependencies, generated files, and release artifacts.
4. Separate code that builds from code that is only a placeholder or proposal.
5. Verify the Infinix X6532 identity and regional/firmware variant from the actual handset.
6. Research the exact chipset, board, boot chain, partition layout, kernel lineage, and source availability.
7. Identify exact stock firmware and a credible recovery method.
8. Review licenses for kernel sources, vendor components, firmware, and third-party dependencies.
9. Produce a short feasibility report: viable, blocked, or unknown—with evidence.
10. Recommend the smallest safe boot milestone and list the tests needed to prove it.

**Do not flash the reference phone as part of the initial audit.**

### Required audit report format

For every finding, include:
- Finding ID.
- Claim.
- Status: VERIFIED / UNVERIFIED / ASSUMED / BLOCKED / NOT APPLICABLE.
- Evidence and source.
- Exact device/firmware scope.
- Risk or consequence.
- Next action.
- Owner and date.

---

## 20. Open questions

These questions must be answered with evidence or explicit project decisions:

1. What exact chipset and board identifier does the X6532 use?
2. Which regional variant and firmware build are available?
3. Is the bootloader unlock officially supported for this exact variant?
4. What boot image format and verified-boot configuration are used?
5. Is matching kernel source published, and does it correspond to the shipped binary?
6. Are device-tree sources and required vendor firmware available?
7. What recovery path can restore the exact stock firmware?
8. Which display and touch drivers are available in the relevant kernel lineage?
9. Which init and userspace base will be used for the first boot?
10. What IPC mechanism best fits the first Rust services?
11. What package format and update model fit the device constraints?
12. Which Android compatibility approach is technically and legally viable?
13. What stable embedding interface would RUSSER expose?
14. What minimum hardware capabilities define the first useful developer build?

---

## Appendix A — Evidence collection checklist

- [ ] Exact model string and regulatory identifiers recorded.
- [ ] Region and firmware build recorded.
- [ ] Build fingerprint and security patch level recorded.
- [ ] SoC and board identifiers corroborated.
- [ ] CPU architecture and ABI recorded.
- [ ] RAM/storage configuration recorded.
- [ ] Bootloader state and official unlock policy documented.
- [ ] Boot image format and partition map documented.
- [ ] Verified-boot and slot behavior documented.
- [ ] Exact stock firmware located and hashed.
- [ ] Recovery procedure documented and independently reviewed.
- [ ] Kernel source provenance checked.
- [ ] Device-tree source provenance checked.
- [ ] Vendor firmware/blob requirements inventoried.
- [ ] Licensing and redistribution constraints recorded.
- [ ] No destructive operation performed during discovery.

## Appendix B — Status vocabulary

- **VERIFIED:** Supported by direct, reproducible evidence for the stated device/build.
- **UNVERIFIED:** Plausible or reported, but not confirmed.
- **ASSUMED:** Temporary planning assumption; must not be treated as fact.
- **BLOCKED:** A known dependency or constraint prevents progress.
- **NOT APPLICABLE:** The item does not apply to the stated scope, with reason recorded.

## Appendix C — Glossary

- **ABI:** Application Binary Interface; defines binary compatibility between compiled components.
- **ADR:** Architecture Decision Record; a concise record of an important technical decision and its consequences.
- **Board:** The hardware platform identity used to describe a specific device design.
- **Device tree:** Data describing hardware to the Linux kernel.
- **IPC:** Inter-process communication.
- **Init:** The first userspace process responsible for starting system services.
- **Kernel:** The core operating-system component managing hardware and system resources.
- **Userspace:** Programs and services running outside kernel mode.
- **Vendor blob:** A proprietary binary component supplied by a hardware vendor.
- **Verified boot:** A boot integrity mechanism that checks software components against trusted metadata.

## Appendix D — Change control

Update this document when a project decision changes or new evidence invalidates an assumption. Keep device-specific evidence in `docs/device/x6532/`, security decisions in `docs/security/`, and significant architecture choices in individual ADR files. Do not silently rewrite an unverified statement as verified; cite the evidence and date the change.
