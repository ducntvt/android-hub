# 0064 — Double tablet raster resolution while preserving logical size

- **Status**: Accepted
- **Date**: 2026-12-10
- **Supersedes**: Tablet creation default in [ADR 0062](0062-tablet-display-preset.md)
  and frame decode budget in [ADR 0063](0063-native-display-resolution.md)

## Context

The 1280 × 800 tablet remains soft when enlarged even after removing transport
downscaling. Fit cannot recover detail absent from the guest framebuffer.

## Decision

Add a bounded 2560 × 1600 tablet preset (both orientations) with density 320,
and make it the default for new Tablet selections. Keep the original 1280 × 800,
density-160 preset in advanced creation and support existing instances unchanged.
Both presets retain the existing Android image. Identify their density through
their unique validated dimensions, without new registry fields.

The explicit-Start compact policy applies 272 DPI / font scale 0.85 to HiDPI,
versus 136 DPI / 0.85 to the original tablet. Doubling framebuffer and density
preserves Android logical width/height while doubling raster detail per axis.

Do not convert existing AVDs between densities: creation owns physical density.
Backend save rejects any density change in addition to the form-factor guard.
Settings retain orientation changes for both tablet presets.

Raise the decode limit to 16 MiB. A 2560 × 1600 RGBA frame is 16,384,000 bytes;
64 KiB metadata headroom fits that cap. Retain profile-specific edge, area and
byte validation, latest-frame coalescing and FPS-limited UI updates.

## Consequences

- Retina and larger viewports can downsample a more detailed source instead of
  enlarging a 1280-pixel image. Enlargement beyond 2560 pixels still has limits.
- Guest GPU, memory bandwidth and frame-upload work increase; this is an explicit
  new device preset, not an automatic mutation triggered by a window resize.
- Old preview devices and stable app data remain intact. The retained local app
  receives a separate HiDPI sample for comparison; no public release is implied.

## Alternatives considered

Changing density alone alters layout but creates no raster detail. Changing only
resolution shrinks app elements in logical units. Dynamic guest resolution while
resizing the host window risks app relayout and unstable resource usage.

## References

- [US-072](../stories/US-072-hidpi-tablet-preview.md)
