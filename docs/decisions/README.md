# Architecture Decision Records (ADRs)

Each record explains the decision at its original revision. Read later decisions
and the [architecture guide](../development/ARCHITECTURE.md) for current behavior.

## When to write one

Write an ADR when you make a decision that:

- Picks one library/approach over another viable alternative
- Changes a layer boundary, dependency direction, or interface contract
- Affects auth, authorization, data persistence, or external integrations
- Removes a previously documented constraint or pattern

Skip an ADR for: bug fixes, refactors that preserve behavior, dependency bumps with no API change, doc-only edits.

## Workflow

1. Copy `template.md` to `NNNN-short-kebab-title.md` (NNNN = next sequential 4-digit number).
2. Fill in: Context, Decision, Consequences, Alternatives considered.
3. Set status to **Proposed**, open a PR.
4. After review, update status to **Accepted** and merge.
5. If later superseded, set status to **Superseded by NNNN** and link the new ADR.

## Status values

- **Proposed** — under discussion
- **Accepted** — adopted for the recorded scope. Check later amendments.
- **Rejected** — evaluated and declined
- **Superseded** — replaced by a later ADR (link to it)
- **Deprecated** — no longer relevant, kept for history

## Index

- [0001 — Record architecture decisions](0001-record-architecture-decisions.md) — Accepted
- [0004 — Rust Device Hub manager](0004-rust-device-hub-manager.md) — Accepted
- [0005 — Embedded emulator display](0005-embedded-emulator-display.md) — Accepted
- [0006 — Frame notifications](0006-frame-notifications.md) — Accepted
- [0007 — Explicit APK install](0007-explicit-apk-install.md) — Accepted
- [0008 — Verified offline backups](0008-verified-offline-backups.md) — Accepted
- [0009 — Restore compatibility](0009-restore-compatibility.md) — Accepted
- [0010 — Journaled restore](0010-journaled-restore.md) — Accepted
- [0011 — Copy space preflight](0011-copy-space-preflight.md) — Accepted
- [0012 — Device wheel input](0012-device-wheel-input.md) — Accepted
- [0013 — Release order](0013-release-order.md) — Accepted
- [0014 — Framebuffer orientation](0014-framebuffer-orientation.md) — Accepted
- [0015 — Explicit clipboard](0015-explicit-clipboard.md) — Accepted
- [0016 — Remove device](0016-remove-device.md) — Accepted
- [0017 — Data root fallback](0017-data-root-fallback.md) — Superseded by 0054
- [0018 — On-demand disk usage](0018-on-demand-disk-usage.md) — Accepted
- [0019 — Creation journal](0019-creation-journal.md) — Accepted
- [0020 — Create space policy](0020-create-space-policy.md) — Accepted
- [0021 — Engine log retention](0021-engine-log-retention.md) — Accepted
- [0022 — SDK preferences](0022-sdk-preferences.md) — Accepted
- [0023 — Managed SDK plan](0023-managed-sdk-plan.md) — Accepted
- [0024 — SDK archive staging](0024-sdk-archive-staging.md) — Accepted
- [0025 — SDK extraction](0025-sdk-extraction.md) — Accepted
- [0026 — SDK tool probe](0026-sdk-tool-probe.md) — Accepted
- [0027 — Java preferences](0027-java-preferences.md) — Accepted
- [0028 — Managed SDK assembly](0028-managed-sdk-assembly.md) — Accepted
- [0029 — Managed SDK discovery](0029-managed-sdk-discovery.md) — Accepted
- [0030 — SDK plan review](0030-sdk-plan-review.md) — Accepted
- [0031 — SDK setup workflow](0031-sdk-setup-workflow.md) — Accepted
- [0032 — SDK cache quarantine](0032-sdk-cache-quarantine.md) — Accepted
- [0033 — SDK package registration](0033-sdk-package-registration.md) — Accepted
- [0034 — SDK cache lock release](0034-sdk-cache-lock-release.md) — Accepted
- [0035 — Combined pointer and touch](0035-combined-pointer-touch.md) — Rejected after QA
- [0036 — Framework scroll bridge](0036-framework-scroll-bridge.md) — Accepted for API 36; native and user trackpad evidence, remaining limits in ADR.
- [0037 — Desktop language and Android version](0037-ui-language-and-version.md) — Accepted
- [0038 — Background engine launcher](0038-background-engine-launcher.md) — Accepted. ADR 0042 replaces the LaunchServices invocation.
- [0039 — Stop engines on Quit](0039-stop-engines-on-quit.md) — Accepted
- [0040 — Organize application modules and owned resources](0040-scaffold-organization.md) — Accepted
- [0041 — Android Hub project name](0041-android-hub-project-name.md) — Accepted. ADR 0042 retires the local path alias.
- [0042 — Retire VM path alias](0042-retire-vm-path-alias.md) — Accepted
- [0043 — Adaptive device workspace](0043-adaptive-device-workspace.md) — Accepted
- [0044 — Observe boot and shutdown progress](0044-observe-boot-and-shutdown-progress.md) — Accepted
- [0045 — Modal feedback and confirmed stop](0045-modal-feedback-and-confirmed-stop.md) — Accepted
- [0046 — Settings drafts and optimistic save](0046-settings-drafts-and-optimistic-save.md) — Accepted
- [0047 — Create request and registered result](0047-create-request-and-registered-result.md) — Accepted
- [0048 — Native APK picker and explicit drop target](0048-native-apk-picker-and-explicit-drop-target.md) — Accepted
- [0049 — Host appearance and semantic palette](0049-host-appearance-and-semantic-palette.md) — Accepted
- [0050 — Keyboard focus and scroll reveal](0050-keyboard-focus-and-scroll-reveal.md) — Accepted
- [0051 — Data catalogs and usage presentation](0051-data-catalog-and-usage-presentation.md) — Accepted
- [0052 — Guest connectivity probe](0052-guest-connectivity-probe.md) — Accepted
- [0053 — Consistent named Rust modules](0053-rust-module-conventions.md) — Accepted
- [0054 — App-owned data root after authorized reset](0054-app-owned-data-root.md) — Accepted
- [0055 — Reuse macOS checks for source tag releases](0055-source-release-automation.md) — Accepted
- [0056 — Immutable Android image per device](0056-immutable-android-image-per-device.md) — Accepted
- [0057 — Ad-hoc app ZIP and DMG distribution](0057-ad-hoc-app-distribution.md) — Accepted
- [0058 — Optional AVD target with verified image identity](0058-optional-avd-target.md) — Accepted
- [0059 — Confirmed app uninstall](0059-confirmed-app-uninstall.md) — Accepted
- [0060 — Contextual workspace controls](0060-contextual-workspace-controls.md) — Accepted
- [0061 — Start-scoped Android display defaults](0061-start-scoped-android-display-defaults.md) — Accepted
- [0062 — Tablet display preset](0062-tablet-display-preset.md) — Accepted
- [0063 — Native display resolution](0063-native-display-resolution.md) — Accepted
- [0064 — HiDPI tablet preset](0064-hidpi-tablet-preset.md) — Accepted
- [0065 — Automatic host display fit](0065-automatic-host-display-fit.md) — Accepted
