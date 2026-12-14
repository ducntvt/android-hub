# 0062 — Add one tablet display preset without changing image identity

- **Status**: Accepted
- **Date**: 2026-12-10
- **Deciders**: Android Hub owner and implementation agent
- **Supersedes**: none

## Context

The user requests a tablet prototype. Current profiles allow only phone-sized
16:9 displays with physical density 320. Large-screen Android UI depends on
logical display dimensions rather than the size of the Hub window.

## Decision

Add one 1280 × 800 (or rotated 800 × 1280) tablet preset, with physical density
160. Reuse the current generic AVD hardware template and verified Phone/Tablet
Android system image; override display geometry/density at creation. This is a
display preset, not emulation of every feature of a particular branded tablet.

The unique validated dimensions identify the preset; no new registry field or
migration is needed. Existing phone presets keep density 320. Creation defaults
to Phone; choosing Tablet changes display defaults only. Settings permit rotation
but do not convert an existing phone to tablet or vice versa. Backend save checks
enforce that boundary because the AVD's density is fixed at creation.

Explicit Start retains ADR 0061: density becomes 136 and font scale 0.85 after
verified boot. Attach/reconnect still do not rewrite guest settings.

## Consequences

- Existing phone profiles, backups and image bindings are unchanged.
- Tablet uses the same image package, without requiring downloads when installed.
- Older Hub releases reject the newly supported dimensions; keep this prototype's
  app/data root isolated from stable user data. Arbitrary presets or conversion
  would require a separate persistence/density design.
- Qualification covers stock Android 16 and common UI, not every app's adaptive layout.

## Alternatives considered

### Only increase Hub zoom

Makes the rendered screen larger without giving Android a tablet-sized logical display.

### Persist a new form-factor and density field

Unnecessary for one bounded preset and would expand migration, backup and validation scope.

## References

- [US-070](../stories/US-070-tablet-preview.md)
- [ADR 0061](0061-start-scoped-android-display-defaults.md)
- [Android virtual device configuration](https://developer.android.com/studio/run/managing-avds)
