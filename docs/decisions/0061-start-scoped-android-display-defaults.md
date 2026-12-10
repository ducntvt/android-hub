# 0061 — Apply Android display defaults only for an explicit Start

- **Status**: Accepted
- **Date**: 2026-12-09
- **Deciders**: Android Hub owner
- **Supersedes**: none; extends [ADR 0044](0044-observe-boot-and-shutdown-progress.md)

## Context

The user requests the smallest Android display/font Settings steps on every Start.
Read-only boot observation also runs when Hub attaches to an existing engine or
reconnects, so it cannot implicitly authorize settings writes.

## Decision

Keep `observe_boot` read-only. Mark only a successful desktop Start for a separate
bounded `apply_compact_display` call after verified readiness. Use the AOSP smallest
step: 85% of physical density, rounded down to an even integer, and font scale 0.85.

Revalidate profile/PID/AVD/ADB transport, pin shell operations to transport ID and
guard writes with boot identity/readiness. Read back both settings and boot identity.
Consume the per-start intent on success or failure; reconnect keeps it consumed.
An explicit new Start schedules it again. Startup timeout preserves pending intent
for the existing manual readiness retry.

## Consequences

- Guest settings persist, but changes made manually during the session remain until
  the next explicit Start. Attaching to already running devices stays read-only.
- No registry schema, resolution, Hub zoom/font or SDK-image changes.
- Cancellation kills the active host child. Applied guest settings are not rolled
  back on cancellation; an interrupted attempt is safe to repeat.
- Boot readiness and settings failures are distinct. A settings failure is persistent,
  names its device and does not prevent Android use; success adds no toast.
- Android image resource overlays may define different steps; this policy targets
  Hub's supported stock Google emulator images and should be rechecked on new images.

## Alternatives considered

### Change the AVD base density

This changes what Android considers Default and does not select its smallest
Settings step. It also leaves font scale unchanged.

### Write settings during every readiness probe

This would overwrite manual choices when reconnecting or attaching to a running
engine. Explicit Start intent provides a narrower trigger.

## References

- [US-057](../stories/US-057-smallest-android-display-on-start.md)
- [AOSP display-size calculation](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/packages/SettingsLib/src/com/android/settingslib/display/DisplayDensityUtils.java)
- [AOSP minimum display scale](https://android.googlesource.com/platform/frameworks/base/+/39f880eaff46159e641563fa27ea05fe4ed201a2/packages/SettingsLib/res/values/dimens.xml)
- [Android 16 font scale steps](https://raw.githubusercontent.com/aosp-mirror/platform_frameworks_base/android16-release/packages/SettingsLib/res/values/arrays.xml)
