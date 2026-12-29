# US-028 — Hide per-device engine launcher from Dock

- **Status**: implemented
- **Created**: 2026-11-16
- **Owner**: Codex

> [Current engine startup](../../crates/infrastructure/src/lib.rs) still generates
> a per-device bundle. Hub runs its engine script through `/bin/bash` as a child
> process instead of opening the bundle through LaunchServices (ADR 0042).

## Contract

Generate per-device agent bundles, launch without foreground activation, and remove Hub-hub naming from newly generated helpers. Preserve running guests, main Hub foreground behavior and authenticated headless transport. Existing running foreground helpers need a future explicit stop/start to pick up the change.

## Verify

[Standard checks and isolated desktop QA](README.md#verification).

```bash
cargo test --locked -p android-hub-infrastructure engine_launcher_is_a_background_agent_with_isolated_identity
```

Check the generated plist with `plutil` and the launcher with `bash -n`. Confirm
Dock behavior on a disposable guest. Do not restart personal guests for testing.

## Evidence

Targeted regression passed: generated plist parsed with macOS plutil, LSUIElement true, separate agent identifier/path per port, shell syntax valid, authenticated headless flags unchanged and legacy launcher marker untouched. fmt check, workspace/all-target clippy -D warnings, app packaging and strict signing passed. Logs: ../reports/android/background-launcher/{test,clippy,build}.log.

No real guest was started/stopped and no Dock observation is claimed for the installed emulator. This change uses Apple's documented agent-app behavior; a currently running legacy helper needs explicit stop/start from the reopened updated Hub. Old bundles are left intact rather than deleting files beneath running processes. Build target cleaned after verification; main app retained.
