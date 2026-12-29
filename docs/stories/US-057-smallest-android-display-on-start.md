# US-057 — Apply smallest Android display and font settings on Start

- **Status**: implemented
- **Owner**: Codex
- **Created**: 2026-12-09
- **Risk lane**: normal
- **Related**: [ADR 0061](../decisions/0061-start-scoped-android-display-defaults.md)

## Context

The user wants Android Display size and Font size at their smallest Settings steps
when starting a device. Apply the defaults after verified boot without additional
persistent UI or success notifications.

## Contract (acceptance criteria)

- [x] Each explicit successful Start schedules one application after boot readiness.
- [x] Use 85% of physical density rounded down to even (320 → 272), and font scale 0.85.
- [x] Existing overrides never compound; Hub attach/poll/reconnect does not overwrite later manual changes.
- [x] Bind writes to device, PID, AVD, transport and boot; read both values back; drop late callbacks.
- [x] Failure is a persistent contextual error, separate from Android boot readiness.
- [x] Full checks, isolated live-guest test and signed main app build pass; cleanup and no commit.

## Out of scope

Hub font/zoom, framebuffer resolution, new settings controls, physical-device settings,
SDK installation and changing the user's currently running guests.

## Affected areas

Infrastructure lifecycle/compact-display API, desktop boot subscriptions and callbacks,
localized error text and tests.

## Verify

Use the serial check below for this story, then follow [isolated desktop QA](../development/DEVELOPMENT.md#desktop-qa).

```bash
RUST_TEST_THREADS=1 bash scripts/check.sh
cargo test --locked -p android-hub-infrastructure compact_display::smoke::applies_smallest_steps_to_disposable_guest -- --ignored --exact --nocapture
git diff --check
```

The opt-in smoke test creates its own temporary data root and Android 16 AVD, uses
the installed SDK, reads back both settings, checks idempotency, stops the owned
engine and removes the root. Never run ignored tests as a group.

## Evidence

Verified on 2026-12-09.

- The opt-in Android 16 smoke test passed in 42.54 seconds. Independent ADB
  readbacks returned physical density 320, override density 272 and font scale
  0.85 before and after reapplication. The owned engine was stopped, all its ports
  were checked free, and its temporary data root was removed.
- The first smoke attempt safely refused a port occupied by an existing engine;
  the fixture now selects a free port without altering other registries/devices.
- Unit coverage includes physical-vs-override density, readback mismatches,
  shell guards against incomplete/replaced boot, explicit Start vs attach/reconnect,
  stale PID callbacks and settings errors independent of successful boot.
- The full check includes 102 desktop, 5 domain, 150 infrastructure and 2 metrics
  tests, 32 Python tests, Clippy with warnings denied, formatting, documentation
  and shell syntax. Twenty-six environment tests are ignored by default; only the
  named new live-guest test was explicitly run.
- A parallel rerun hit a pre-existing SDK catalog test's file-lock contention;
  final verification uses `RUST_TEST_THREADS=1`. macOS backup fixture operations
  require running the checks outside the filesystem sandbox.
- Main optimized development bundle built and passed strict deep signature
  verification. Binary UUID matches the source build:
  `98199934-E774-3203-924F-825971A50574` (arm64).
- Live verification covers the installed stock Android 16 image. Other supported
  stock versions use the same AOSP policy; no OEM overlay images were tested.
- Existing future-Rust compatibility notice for dependency `block 0.1.6` remains;
  no dependencies were upgraded. Edits are uncommitted.

QA data and disposable build caches were cleaned; main app retained.
