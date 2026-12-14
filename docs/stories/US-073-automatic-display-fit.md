# US-073 — Automatic host display fit

- **Status**: implemented
- **Owner**: Codex
- **Created**: 2026-12-10
- **Risk lane**: normal
- **Related**: [ADR 0065](../decisions/0065-automatic-host-display-fit.md)

## Context

The user requests removing redundant zoom percentages and detecting host DPI,
usable screen area and resizing when moving between a Retina MacBook and Full HD.

## Contract (acceptance criteria)

- [x] No zoom picker, Native 1:1 or obsolete zoom shortcut/help remains.
- [x] Phone/tablet frames always fit single/split/focus stages with preserved aspect.
- [x] Main-thread host geometry is refreshed before every explicit Start,
      including create-and-start, and on open/move/resize/focus plus existing Tick.
- [x] DPI/work-area/content-size changes cancel active guest gestures; guest
      resolution, density, unsaved settings and sessions remain unchanged.
- [x] Oversized/off-screen windows recover to the usable area; normal spanning
      windows, live drags/resizes and fullscreen are respected.
- [x] Rebuilt preview binary passes checks and native resize/layout smoke;
      verify QA app/guest cleanup and preserve sample data.

## Verify

```bash
RUST_TEST_THREADS=1 bash scripts/check.sh
cargo build --locked -p android-hub
git diff --check
```

Native QA: no zoom control; HiDPI tablet fits after window resizing and split/focus
changes. Read guest dimensions/density before/after. Check monitor transfer on
the real pair when available; otherwise record the physical-monitor coverage limit.

## Evidence

Review on 2026-12-14 found that two 220pt headers exceeded the available space
at 1000pt with the sidebar and settings open. Each header now fits its 189pt
slot. The layout matrix checks both headers together with the gap and padding.
The creation test also covers reselecting the current device type after changing
the resolution or orientation. The native observations below predate these fixes.

- `scripts/check.sh`: 265 Rust tests passed (26 opt-in tests ignored), 32 Python
  tests passed; formatting, Clippy, shell syntax and documentation checks passed.
- `cargo build --locked -p android-hub` and `git diff --check` passed. Retained
  Tablet Preview build `20261210.4` contains this binary; strict deep code-signature
  verification passed. Sample profiles/data remain in place.
- Geometry tests cover phone/tablet portrait and landscape, single/split stages,
  panels/sidebar, scale factors 1, 1.25, 1.5, 2 and 3, negative monitor origins,
  oversized/off-screen/spanning windows and unchanged guest/draft state.
- Native CUA smoke used the identical binary in an isolated `/tmp` QA bundle,
  with copied profile metadata only, no guest launched. Observed no zoom picker,
  tablet-shaped stopped cards, Single/Split and Focus layouts, native window
  maximize/restore, and a vertical resize from 2400×1664 to 2400×1344 screenshot
  pixels with the tablet card fitting and centered. QA was closed afterward.
- Coverage limit: launching the retained bundle from the automation environment
  blocked on macOS Desktop-folder authorization while opening `ui-language`;
  a process sample and narrowly filtered TCC log confirmed this preceded the
  host-display code. No permissions were changed. Live guest before/after density
  readback and a physical Retina→Full HD transfer were not completed in this run;
  guest-invariance and monitor transitions are covered by automated tests.
- Process inspection confirmed QA/Preview and both sample guests were stopped.
  Removed the disposable QA bundle, task logs and Cargo build caches; retained
  the requested Preview app and sample data. Build, Preview and QA Mach-O UUIDs
  matched (`EF33EE8F-14DF-3626-A111-B01311D7875C`); bundle signing changes signature
  bytes without changing the compiled program.
