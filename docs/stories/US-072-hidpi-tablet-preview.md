# US-072 — HiDPI tablet preview

- **Status**: implemented
- **Owner**: Codex
- **Created**: 2026-12-10
- **Risk lane**: normal
- **Related**: [ADR 0064](../decisions/0064-hidpi-tablet-preset.md)

## Context

Native capture removes the 854-pixel bottleneck, but the original 1280 × 800 guest
still lacks enough source pixels for larger Retina/external-display viewports.
The user requests a rebuilt preview that addresses this remaining blur.

## Contract (acceptance criteria)

- [x] New Tablet creations default to 2560 × 1600 with physical density 320.
      Advanced creation retains the original 1280 × 800 option.
- [x] Explicit Start applies density 272 and font scale 0.85, preserving the
      original tablet's logical display size while doubling each raster dimension.
- [x] Existing devices keep their density; in-place density conversion is rejected.
- [x] Native frame transport supports the larger payload within a 16 MiB cap,
      with per-profile dimensions, area and byte validation.
- [x] Rebuild the retained Preview, create a separate Tablet HiDPI sample, verify
      live dimensions/density and native UI, and stop/close the test session.

## Out of scope

Guest migration, dynamic guest resizing, arbitrary resolutions, 4K guarantees,
changing the stable app, commits, push and release.

## Verify

```bash
RUST_TEST_THREADS=1 bash scripts/check.sh
cargo build --locked -p android-hub
git diff --check
```

Verify bundle signature, live size/density/font scale and Android logical size.
Compare Fit and Native 1:1 in the sample. Preserve old sample data and verify
preview processes exit at handoff.

## Evidence

- Full check passed: 265 Rust tests, 32 Python tests, formatting, Clippy with
  warnings denied, documentation and shell checks; 26 environment tests ignored.
  Re-ran display/compact tests after final coverage updates; locked desktop build passed.
- Replaced only the retained preview executable, set bundle build `20261210.3`,
  re-signed and verified its strict deep signature. Stable app/data unchanged.
- Created `Tablet HiDPI` through the native creation dialog (Android 16,
  2560 × 1600, 3072 MiB, 2 CPU, 30 FPS). Sample uses port 5588; the temporary
  reservation protecting the stable app's port was removed after creation.
- Live readback: physical size `2560x1600`, physical density `320`, override `272`,
  font scale `0.85`; Android config `sw941dp-w1506dp-h941dp-xlarge-land`
  (other qualifiers omitted), matching the original tablet's logical dimensions.
- Native UI verified: Fit, Native 1:1, Cmd+0 returning to Fit, app-drawer drag,
  tapping Settings, and readable Settings text. Native mode exceeds the viewport
  at this source resolution as expected; Fit downsamples the larger source.
- One smoke sample showed Hub RSS about 213 MiB and CPU about 92% of one core
  while displaying the guest; this is not a game/performance qualification.
- Retained both devices under `dist/tablet-preview/data`, with HiDPI first in the
  list. Closed preview through its window close button, verified both app and
  HiDPI engine processes exited and ADB no longer lists the guest.
- No commit, push or public release performed.
