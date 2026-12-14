# US-070 — Tablet preset preview

- **Status**: implemented
- **Owner**: Codex
- **Created**: 2026-12-10
- **Risk lane**: normal
- **Related**: [ADR 0062](../decisions/0062-tablet-display-preset.md)

## Context

The user wants to try a tablet-shaped Android device using an existing Android
image, after seeing the distinction between Hub zoom and Android large-screen UI.
Provide a separate local preview with one sample device, without publishing a release.

## Contract (acceptance criteria)

- [x] Creation offers Phone / Tablet; Tablet starts landscape at 1280 × 800.
- [x] Tablet uses physical density 160; explicit Start keeps font scale 0.85 and
      applies the existing smallest-density policy (136 for this preset).
- [x] Phone settings and image identity remain unchanged. Both tablet orientations
      survive creation recovery and settings; changing an existing device type is rejected.
- [x] Native UI and live Android 16 readback demonstrate a large-screen configuration.
- [x] Deliver an isolated Tablet Preview app and sample device, closed/stopped at handoff.

## Out of scope

Physical-device branch, new system images, arbitrary resolutions/DPI, conversion
of existing devices, automatic migration, commits, push and release.

## Affected areas

Domain size validation, creation/configuration, creation/settings UI and localization.
No registry fields or dependency changes.

## Verify

```bash
RUST_TEST_THREADS=1 bash scripts/check.sh
cargo build --locked -p android-hub
git diff --check
```

Package the built binary with the isolated QA launcher into the retained preview
folder. Verify its signature. Create one tablet through the UI, start it, inspect
Android Settings and read back `wm size`, `wm density`, `font_scale`, and
`cmd activity get-config`. Close the preview and verify its guest has stopped.

## Evidence

- Full check passed: 262 Rust tests, 32 Python tests, formatting, Clippy with
  warnings denied, documentation links and shell syntax. Environment tests stayed ignored.
- Locked desktop build and strict deep signature verification passed.
- Native UI: created `Tablet Demo` using the Tablet picker and Android 16,
  started it, opened the app drawer and Settings, and returned Home using Hub's
  navigation control. Landscape home widgets, wide dock and tablet taskbar appeared.
- Live readback: physical size `1280x800`, physical density `160`, override
  density `136`, font scale `0.85`; Android configuration includes
  `sw941dp-w1506dp-h941dp-xlarge-land` (other qualifiers omitted).
- Retained deliverable: `dist/tablet-preview/Android Hub Tablet Preview.app`
  with its separate `data/` root and sample device. Stable app/data were not replaced.
- Stopped sample guest (5586), closed preview, verified both processes exited;
  ADB still lists the pre-existing user guest (5584) only.
- The initial preview was tested locally on `feature/tablet-preset`.
