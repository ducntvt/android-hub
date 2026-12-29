# US-074 — Simpler controls and product guidance

- **Status**: implemented
- **Created**: 2026-12-15
- **Risk lane**: normal
- **Related**: [Scope](../product/PLAN.md), [Roadmap](../product/ROADMAP.md)

## Context

People setting up their first Android device should see everyday actions before
technical details. Existing users still need access to the same controls.

## Contract

- [x] Separate current capabilities from priorities and preserve historical paths.
- [x] Keep workspace and setup actions. Collapse specifications and paths.
- [x] Preserve draft edits and reveal paths on verification errors.
- [x] Check the small Vietnamese layout and larger English layout.

## Out of scope

Changes to device data, SDK selection rules, defaults and release packaging.

## Verify

```bash
bash scripts/check.sh
cargo build --locked -p android-hub
```

Use isolated QA data to check both languages, create and settings disclosures,
the verification buttons and the workspace at 1000 × 640 and a larger size.

## Evidence — 2026-12-15

The locked desktop build and final local check passed (313 tests, 26 ignored).
The SDK catalog test failed on one intermediate run and passed on rerun without
changes to the SDK backend. The cause is unresolved.

Isolated QA used a stopped fixture profile. Checked the Vietnamese workspace,
device settings, creation and SDK panels at 1000 × 640. Replaced ambiguous
folder names with selection labels and checked English creation and SDK setup
at 1200 × 800. No guest boot or SDK installation. Both QA processes exited and
the temporary bundles were removed.
