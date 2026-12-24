# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Android Hub: Rust (edition 2024, toolchain pinned to 1.96.1 in `rust-toolchain.toml`) + Iced 0.13.1
desktop app that manages Android Emulator devices and USB phones
via ADB/scrcpy on macOS Apple Silicon only. Many docs are written in Vietnamese.

## Commands

- Full local check, same as CI (fmt, tests, `clippy -D warnings` for the workspace and `tools/metrics`, Python script tests, docs link check, shell syntax): `bash scripts/check.sh`
- Single crate / single test: `cargo test --locked -p android-hub-infrastructure <test_name>`. Packages: `android-hub` (desktop), `android-hub-domain`, `android-hub-infrastructure`. `tools/metrics` is excluded from the workspace: `cargo test --manifest-path tools/metrics/Cargo.toml --locked`.
- Python script tests: `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts -p 'test_*.py'`
- Build a branch with `cargo build --locked -p android-hub`. Follow [Desktop QA](docs/development/DEVELOPMENT.md#desktop-qa) to package that debug executable in a fresh directory with isolated data. The default QA CLI copies the root main bundle.
- Reserve `bash scripts/build-android-hub.sh` for a requested main build. It replaces the root `Android Hub.app`. See [bundle retention](AGENTS.md) and [release packaging](docs/development/RELEASING.md).
- Always pass `--locked`; do not upgrade dependencies incidentally.
- Do NOT run `#[ignore]` tests as a group: some create AVDs, use SDK tools, boot guests or inspect host processes/ports. Run them one at a time with a disposable `ANDROID_HUB_ROOT` after reading their prerequisites. `check.sh` never opens Hub, boots Android or installs SDK packages.

## Architecture (big picture)

- Dependencies flow `desktop → infrastructure → domain`.
  - `domain`: pure Profile/Runtime/validation, no I/O.
  - `infrastructure`: `Backend` facade (`src/lib.rs`) over the JSON registry (`hub-profiles.json`, written via atomic rename), the `hub.lock` cross-process mutation lock, SDK/ADB/avdmanager, engine process spawn/stop, backup/restore/removal with journals and startup recovery, the gRPC display/input transport (`display.rs`, tonic; port = ADB console port + 3000), and `mirror.rs` (ADB smart-socket discovery, scrcpy stream). SDK internals under `sdk/` stay private behind the facade.
  - `desktop`: Iced app. `app.rs` state, `app/message.rs` events, `app/update.rs` transitions and async dispatch, `app/runtime.rs` subscriptions, `app/ui*.rs` views, `app/screen.rs` Android canvas and input mapping, `i18n.rs` EN/VI catalog. Never run shell commands/subprocesses from widgets or view code.
- Recurring patterns:
  - Async work binds to identity tokens (device ID, PID, boot ID, ADB transport, epoch/generation), and stale results are dropped.
  - Mutations require "engine stopped + port free" under the lock.
  - Multi-step disk changes go journal → rename → receipt, with recovery on lock/initialize.
  - USB actions target the selected phone and ADB transport. Keep them separate from emulator lifecycle and registry mutations.
- Required source inputs (not cache): `crates/infrastructure/resources/sdk-install-plan.json`, the embedded DEX files in `crates/infrastructure/android/`, `crates/infrastructure/assets/scrcpy`, `crates/infrastructure/proto/`, and the desktop logo. Regenerate them only with their scripts.

## Conventions

- User-facing Hub text needs both English and Vietnamese (`i18n.rs`). Reuse the controls, icons and tooltips described in `docs/design/UI-STYLE.md`.
- Naming: kebab-case for packages and scripts, snake_case for modules; use `module.rs` + `module/` rather than `mod.rs`.
- Branches: `feature/*` and `fix/*` branch from `develop`; PRs target `develop`.
- Leave changes uncommitted unless the user asks for a commit. Commit style: `fix: …` / `feat: …` / `docs: …`. Do not add AI `Co-Authored-By` trailers (see CONTRIBUTING.md).
- Record visible changes under Unreleased in `CHANGELOG.md`.

## Project documentation for agents

When making non-trivial changes, consult:

- @docs/development/ARCHITECTURE.md — boundary rules, layers, patterns to follow / avoid
- @docs/decisions/ — Architecture Decision Records (ADRs); see `README.md` for index
- @docs/stories/ — bounded work packets with verify-all commands; see `README.md` for workflow

For normal-sized features, write a story using `docs/stories/template.md` and follow it through `planned → in_progress → implemented`. Run all commands under `## Verify` before marking implemented.

If a change alters a layer boundary, picks between viable alternatives, or affects auth/data/contracts, write a new ADR using `docs/decisions/template.md`.

## QA session cleanup

User instruction (2026-12-14): keep only the latest verified main build at
`Android Hub.app`. Follow [AGENTS.md](AGENTS.md) for branch builds and remove
their test apps after QA.

User instruction (2026-11-16): close test Android Hub apps after each test session. Verify their processes have exited. Keep the user's main Hub and existing Android guests running unless stopping them is explicitly part of the authorized test. Do not leave multiple QA windows open after handoff.

User instruction (2026-11-16): remove disposable build/test artifacts at handoff. Record temporary paths created for a task, close their QA apps and remove their temporary checkouts/bundles when finished. Use `PYTHONDONTWRITEBYTECODE=1` for Python checks. Do not classify an AVD, registry, backup, SDK install, embedded DEX or bundled SDK manifest as cache. Keep the main app; do not rebuild after cleaning `target/` solely to verify cleanup. Runtime relocation requires a separate migration, not a folder rename.

## Current data layout

As of US-045 (2026-11-18), default app data lives directly in
`~/Library/Application Support/Android Hub`; `ANDROID_HUB_ROOT` is an explicit
QA data root with no legacy suffix. The user authorized deleting the old
`experiments/p0/runtime` and recreating devices, not migrating AVDs. Do not
recreate that experimental tree. Metrics source is `tools/metrics`. Future
cleanup must preserve populated app data unless explicitly authorized again.
