# US-056 — Simplify workspace, settings and feedback

- **Status**: implemented
- **Owner**: supervising agent with workspace, settings and feedback agents
- **Created**: 2026-12-09
- **Risk lane**: normal
- **Related**: [ADR 0060](../decisions/0060-contextual-workspace-controls.md)

## Context

The Wasmdroid UI review found repeated state labels, permanently disabled controls
and long help text in Android Hub. The user authorized three supervised agents to
implement the complete shortlist, then validate and build the app.

## Contract (acceptance criteria)

- [x] Remove the idle footer; keep task progress and stale-state failures visible when relevant.
- [x] Put History in a compact control and Stop beside its target device, retaining explicit ID/PID confirmation.
- [x] Stopped cards show Start without an ANDROID label or unusable navigation bar.
- [x] Combine zoom controls, reduce repeated device metadata, and collapse search for a short list while retaining Cmd+F.
- [x] Provide reversible workspace focus mode without losing drafts or device identity.
- [x] Keep practical configuration visible; disclose data, diagnostics and shortcut help on demand.
- [x] Shorten notifications and helper text in VI/EN while retaining destructive consequences, error persistence and keyboard access.
- [x] Run automated checks, inspect the native UI in isolated QA, build and verify the main app; leave edits uncommitted.

## Out of scope

Engine changes, Quick Boot, data migration, dependency upgrades, publishing and commits.

## Affected areas

Desktop UI, localized copy, presentation state and event routing. Infrastructure
and domain operations retain their existing contracts.

## Verify

```bash
bash scripts/check.sh
git diff --check
bash scripts/build-android-hub.sh
codesign --verify --deep --strict 'Android Hub.app'
```

Native QA: single/split stopped devices, search shortcut, focus exit, clean/dirty
settings, disclosures, VI/EN and light/dark. Stop identity and stale-PID behavior
are exercised by unit tests without stopping the user's Android guests.

## Evidence

Verified on 2026-12-09 by the supervising agent after all three agents completed
implementation and cross-review.

- Full `scripts/check.sh` passed: 100 desktop, 5 domain, 147 infrastructure and
  2 metrics tests; 32 Python tests; workspace/metrics Clippy with warnings denied;
  formatting, documentation and shell syntax checks. The 25 environment-dependent
  infrastructure tests remained ignored. Backup fixture tests required an
  unsandboxed rerun because macOS file operations returned `EPERM` in the sandbox.
- Added regressions for per-device Stop with another device's unsaved draft,
  focus/search draft preservation, cancellation of hidden connectivity probes and
  rejection of late results, and captured device names in backup/restore failures.
- Native QA used a separate data root with two synthetic stopped profiles, at
  1000 × 640 content size. Checked single/split, 50% zoom with the inspector open,
  focus enter/exit, Cmd+F and filtering, clean/dirty settings, Data/Diagnostics
  disclosures, shortcut help, EN/light and VI/dark, error Details and Escape.
- QA caught and fixed first-character focus loss when the dirty label inserted a
  widget before the name field. Retested continuous typing of `Unsaved QA name`,
  restoring the original name and retaining the draft across focus/search.
- A deliberate backup attempt against the synthetic profile produced a persistent
  compact error with the correct device name; Copy error is only in Details.
  No real Android guest was started or stopped. Running-device transitions and
  Stop identity guards were reviewed and unit tested, not exercised on a live guest.
- Main optimized development bundle built and passed strict deep code-signature
  verification. Source binary and packaged binary UUID matched:
  `C20DD23A-204F-35DA-B834-4FFAC5EE3270` (arm64).
- QA app was closed and process exit verified; disposable QA and build artifacts
  were removed. Main app retained; all source edits remain uncommitted.

The build reports the existing future-Rust compatibility notice for dependency
`block 0.1.6`; it does not fail the current pinned toolchain or Clippy checks.
