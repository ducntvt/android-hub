# 0060 — Show workspace controls and help when needed

- **Status**: Accepted
- **Date**: 2026-12-09
- **Deciders**: Android Hub owner and supervised implementation team
- **Supersedes**: none; refines [ADR 0045](0045-modal-feedback-and-confirmed-stop.md)

## Context

The user requested less UI clutter and shorter instructions after a hands-on
Wasmdroid comparison. Android Hub supports multiple persistent devices and must
retain unambiguous targets, unsaved settings and destructive-action safeguards.

## Decision

Show controls according to device state; move infrequent configuration and
diagnostics behind disclosures. Replace the permanent footer with compact History
and per-device Stop controls. A confirmed stop is bound to its captured device ID
and PID, independently of the inspector selection; the backend still revalidates
identity. Focus/search/disclosure changes affect presentation only.

## Consequences

- More space goes to Android, and routine operation needs less reading.
- Secondary actions require opening a disclosure or menu; keyboard paths remain available.
- Focus mode preserves drafts and sidebar preference. Search and inspector commands
  must restore visible controls; hiding a running connectivity probe cancels it.
- Error/unknown outcomes remain persistent. Destructive warnings keep consequences;
  Copy error remains available inside Details with its existing safe-summary policy.

## Alternatives considered

### Keep all controls and shorten only text

This leaves the idle footer, disabled bars and duplicated metadata taking space.

### Copy Wasmdroid's complete layout

Its single temporary device does not provide the identity and data-management
requirements of Hub's multiple persistent Android devices.

## References

- [US-056](../stories/US-056-simplify-workspace-and-feedback.md)
- [Wasmdroid](https://wasmdroid.dev/), inspected on 2026-12-09.
