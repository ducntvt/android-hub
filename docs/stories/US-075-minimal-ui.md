# US-075 — Compact workspace and setup

- **Status**: implemented
- **Created**: 2026-12-15
- **Risk lane**: normal
- **Related**: [US-074](US-074-general-audience.md), [UI style](../design/UI-STYLE.md)

## Context

At 1000 × 640 the previous creation form required scrolling past successful
checks to reach advanced settings. Opening SDK setup lost the creation draft.

## Contract

- [x] Show both pickers, advanced settings, start option and actions together
  in the default ready state. Keep blocking errors and download sizes visible.
- [x] Restore the draft after SDK setup and check the environment again.
- [x] Keep the device name stable and editing actions below the scroll area.
- [x] Keep all nine per-device controls, keyboard focus and narrow layout rules.
- [x] Clear verification status when a path is edited.

## Out of scope

Guest configuration changes, data migration, distribution and new device actions.

## Verify

```bash
cargo build --locked -p android-hub
bash scripts/check.sh
```

## QA

At 1000 × 640, isolated stopped fixtures showed the default creation form
without scrolling in Vietnamese (light) and English (dark). The Vietnamese
draft retained its edited name after returning from SDK setup. Split view with
advanced settings open showed the saved name and pinned save/discard actions.
Checked keyboard focus in the English form and the flat Hub settings panel.

Follow-up at the same size covered checkmarks in both palettes and duplicate
name feedback directly below the input. Opening Create with ⌘N from History
hid the background tooltip while the device type menu remained usable.
After switching headings to Helvetica Neue Medium, verified Vietnamese accents
in the light settings panel and dark creation form. Editing `pixel` to `pixel2`
kept keyboard focus, cleared the error and enabled Create. No device was created.
No live guest, SDK installation or VoiceOver test was performed.
