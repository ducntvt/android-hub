# 0065 — Always fit devices and observe host display geometry

- **Status**: Accepted
- **Date**: 2026-12-10
- **Supersedes**: manual zoom in [ADR 0063](0063-native-display-resolution.md)

## Decision

Remove manual percentage/Native zoom state, picker and shortcut. Compute device
size from the actual available stage on every layout, preserving aspect ratio
and accounting for host physical pixel boundaries. Pending frames use profile
geometry until the first real frame arrives.

Use the existing objc2 AppKit dependency, enabling NSWindow/NSScreen/NSEvent
bindings, with MainThreadMarker and typed APIs. Observe the app's main window,
its screen visibleFrame (excluding Dock/menu bar), backing scale and content size.
Read synchronously before dispatching every Start, including create-and-start.
Refresh on Opened/Moved/Resized/Focused and reuse the existing three-second Tick
for monitor removal, Dock changes and post-drag recovery. No new polling worker,
shell command, external display setting or async stale-response race is introduced.

Shrink oversized windows and recover entirely off-screen windows into the usable
area, permitting a smaller content minimum when the display cannot fit the normal
1000 × 640 minimum. Leave ordinary partially spanning windows alone. Skip native
window mutation while mouse buttons are held, during live resize and in fullscreen;
the next idle refresh retries. No automatic enlargement when returning to Retina.

Cancel held guest input when the observed coordinate space changes. Android
framebuffer, density, image and running engine are not changed; native source
capture remains bounded as in ADR 0064. If AppKit has no main window yet, keep
the responsive Fit fallback and retry on subsequent window events/Tick.

## Consequences

One presentation path supports phone/tablet, single/split and Retina/standard
display scales. Full-HD transitions can reduce rendered pixels without restarting
Android. Source resolution still limits useful detail when a viewport is larger
than the guest framebuffer. Window recovery may wait up to the existing Tick
interval after a drag ends; it does not fight the user's live drag.

## References

- [US-073](../stories/US-073-automatic-display-fit.md)
- Local objc2-app-kit 0.3.2 generated NSWindow/NSScreen/NSEvent API bindings.
