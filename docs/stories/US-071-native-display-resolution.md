# US-071 — Preserve native display detail

- **Status**: implemented
- **Owner**: Codex
- **Created**: 2026-12-10
- **Risk lane**: normal
- **Related**: [ADR 0063](../decisions/0063-native-display-resolution.md)

## Context

The tablet preview looks blurred because Hub requests frames with an 854-pixel
long edge and stretches them to fill a larger viewport. The user asks for a
general solution across device and host display sizes.

## Contract (acceptance criteria)

- [x] All supported phone/tablet profiles request native frames in either orientation.
- [x] Frame validation bounds dimensions, pixel count and RGBA byte length;
      the transport cap and latest-frame queue remain bounded (16 MiB after US-072).
- [x] Native 1:1 zoom maps guest pixels to physical host pixels, including Retina.
      Fit and its existing relative zoom levels retain their behavior.
- [x] Window movement/resize refreshes host display scale; changing geometry
      releases active guest input.
- [x] Rebuild retained Tablet Preview, verify live frame resolution and native UI,
      then stop the sample and close the preview. Preserve stable app/data.

## Out of scope

Automatic guest resolution changes, arbitrary/4K presets, claims of lossless
enlargement beyond source resolution, commits, push and release.

## Verify

```bash
RUST_TEST_THREADS=1 bash scripts/check.sh
cargo build --locked -p android-hub
git diff --check
```

Verify the rebuilt preview signature. Exercise Fit, Native 1:1 and navigation
on the sample tablet. Native size should halve in logical points on a 2× display.
Check process cleanup without stopping the user's pre-existing guest.

## Evidence

- Full checks passed: 265 Rust and 32 Python tests, formatting, Clippy with
  warnings denied, documentation links and shell syntax. 26 environment tests ignored.
- Native sizing tests cover host scales 1, 1.25, 1.5, 2 and 3, both orientations,
  phone/tablet sizes and invalid scale values. State tests verify input release
  on scale changes and returning from Native to Fit.
- RPC test decodes the actual outgoing screenshot request and verifies the
  native bounding box (extended to 2560 × 2560 for US-072). Frame tests cover every
  supported native size, rotation, malformed payloads and bounds.
- Locked desktop build and strict deep signature verification passed. Updated
  retained Tablet Preview executable in place, preserving sample data.
- Initial visual attempt was blocked by `noWindowsAvailable`; the follow-up
  [US-072](US-072-hidpi-tablet-preview.md) completed native qualification on the
  HiDPI sample: Fit, Native 1:1, Cmd+0, app drawer and Settings. Live Android
  resolution/density were verified, and the app/guest exited after testing.
