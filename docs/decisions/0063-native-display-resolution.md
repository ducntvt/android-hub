# 0063 — Preserve native frames and distinguish physical pixel zoom

- **Status**: Accepted
- **Date**: 2026-12-10
- **Supersedes**: screenshot sizing in [ADR 0014](0014-framebuffer-orientation.md)

## Context

The fixed 854 × 854 screenshot request discards source detail before rendering.
Tablet previews and larger phone profiles therefore blur even when the host has
enough physical pixels. Iced measures layout in logical points, which differ from
physical display pixels on Retina and other scaled displays.

## Decision

Request a square bounding box whose edge is the profile's native long edge.
The emulator preserves aspect ratio and can rotate without reconnecting. Validate
returned dimensions against that edge, pixel count against the profile's native
area, and byte length against RGBA. Keep the 8 MiB decode cap: the largest supported
1080 × 1920 RGBA frame plus protocol metadata fits. Future larger presets must
explicitly revisit this budget rather than silently exceeding it.

Keep Fit and relative zoom behavior. Add Native 1:1 to the existing zoom picker:
divide frame pixels by the current host window scale to obtain logical size.
Refresh the scale on window open, move, resize and focus; release active input
when a scale or zoom change alters geometry. Input still maps against guest
dimensions and orientation, independently of presentation zoom.

## Consequences

- One transport rule covers all supported phone/tablet sizes and orientations.
- Native frames increase transfer and texture-upload work (tablet RGBA is about
  3.9 MiB per frame); queues remain coalesced and UI cadence remains FPS-capped.
- Native 1:1 preserves the source pixel count on standard and Retina displays.
  Fit/zoom may enlarge beyond the source, which necessarily softens detail.
- No automatic ADB resolution/DPI mutation occurs when a window moves or resizes.
  Higher-resolution guests require an explicit preset change/design.
- No new permanent status text or toolbar button is needed.

## Alternatives considered

Increasing the fixed cap only for tablets leaves phone profiles degraded.
Nearest-neighbor enlargement makes edges blocky without recovering lost detail.
Viewport-driven guest resolution changes would alter Android app layouts and
memory usage while resizing the Hub, so they are outside this display-only fix.

## References

- [US-071](../stories/US-071-native-display-resolution.md)
- [Tablet preset](0062-tablet-display-preset.md)
