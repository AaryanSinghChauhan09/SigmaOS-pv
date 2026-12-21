# SigmaOS-pv — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-pv` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Pipe progress monitor (pv-inspired): rate, ETA, percentage through stdin/stdout with human-readable stats
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-pv` · Version `0.1.0` · Kind `component` · Category `unclassified`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** cargo test
- **Next Milestone:** runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 3 source file(s), 459 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-pv.git` · Last Commit: `cf07360 (2026-12-08) docs: add CHANGELOG.md (fleet contract)` · Dirty Paths: 4

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `sigmaos-pv`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Not Registered
- **GitHub Wiki Staging (`wiki/`):** Missing
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Containers, Virtualization, Cloud & Observability)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Podman & QEMU/KVM (rootless OCI containers & VM isolation); Kubernetes (declarative reconciliation loops); Prometheus, OpenTelemetry & Vector (metrics & structured logs).

- Default to rootless execution, cgroups v2 resource limits, and minimal container/VM attack surfaces.
- Implement idempotent reconcile loops that converge toward declared state without leaking resources.
- Emit structured logs and bounded-cardinality metrics with correlation IDs.
- Test lifecycle cleanup (tear-down on error), quota enforcement, and telemetry serialization.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Generate clean component documentation in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: runtime integration.

### 4.2 Architecture & Feature Roadmap (Containers, Virtualization, Cloud & Observability)

1. Support rootless OCI/QEMU isolation, cgroups v2 quotas, and idempotent state reconciliation (Podman/Kubernetes pattern).
2. Emit OpenTelemetry-compatible structured traces and bounded-cardinality metrics.
3. Add lifecycle tear-down, quota-breach, and telemetry serialization tests in CI.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** runtime integration
- **Test evidence:** cargo test
- Declared next milestone: runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
