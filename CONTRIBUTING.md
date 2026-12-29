# Contributing

Android Hub is a private, source-distributed project. Access is granted by the
owner. Read [development](docs/development/DEVELOPMENT.md) and [setup](docs/guides/SETUP.md) before
running device operations. Repository access does not authorize public redistribution.

## Branches and pull requests

- `main`: reviewed baseline for releases.
- `develop`: integration branch for the next release.
- `feature/<short-name>` and `fix/<short-name>`: short-lived branches from `develop`.
- `hotfix/<short-name>`: urgent fix from `main`; bring it back into `develop` too.

```bash
git switch develop
git pull --ff-only origin develop
git switch -c fix/display-reconnect
```

Open a focused PR into `develop`. Explain the problem, resulting behavior,
verification and material limits. Use a merge commit for `develop → main` and
`main → develop` to preserve shared history; do not repeatedly squash long-lived
branch promotion. Feature PRs may use squash merge. Remove merged short-lived
branches when no longer needed. Do not force-push shared branches or release tags.

For a solo maintainer, PRs still record intent/checks, but another reviewer's
approval is not a requirement. Install the local checks once per Apple Silicon clone:

```bash
bash scripts/install-mac-ci.sh
```

Before pushing a branch other than `main`, Git runs `scripts/mac-ci.sh` once per
distinct outgoing commit tip. A failure stops the push. The hook runs code on
your Mac, so push only reviewed, trusted commits. Each run uses a temporary clone
and app bundle, ignores uncommitted edits and reuses `target/mac-ci`. Run
`bash scripts/mac-ci.sh` to check HEAD manually. To remove this hook, delete only
the installed copy of `pre-push` in the repository's Git hooks directory.

For PRs into `develop`, verify the pushed tip locally and wait for Android helper
checks on GitHub. GitHub merges and pushes from other clones do not trigger this
Mac's hook. To check a merge locally, fetch and run
`bash scripts/mac-ci.sh "$(git rev-parse origin/develop)"`.
PRs into `main` still require the hosted macOS ARM64 check. Branch protection
and rulesets are configured separately.

## Code conventions

Use default rustfmt and resolve Clippy warnings. Rust modules/functions use
snake_case, types use UpperCamelCase, Cargo packages/examples use kebab-case.
Prefer `module.rs` with a `module/` child directory. Keep pure rules in `domain`,
process/storage work in `infrastructure`, and Iced state/update/view in `desktop`.
Never invoke shell commands from widget rendering.

Reuse existing UI styles/icons/localization. User-facing Hub text needs both
English and Vietnamese; do not translate user names, paths or external licenses.
Do not upgrade dependencies incidentally in a UI/docs change. Keep both Cargo.lock
files. Required DEX, SDK manifest, logo and protocol files are source/build inputs.

## Verification

```bash
bash scripts/check.sh
```

For app changes, also package and verify:

```bash
bash scripts/build-android-hub.sh
codesign --verify --deep --strict 'Android Hub.app'
```

Do not run ignored tests as a group: some download data, use SDK tools, create
AVDs or boot guests. Read each test's prerequisites and use disposable data.
Report skipped coverage accurately. A passing build does not establish gameplay
compatibility or frame-rate performance.

Normal multi-file changes should have a bounded [story](docs/stories/README.md).
Record meaningful architectural/data-contract decisions in an [ADR](docs/decisions/README.md).
Small fixes and documentation edits can stay concise.

## Data, cleanup and commits

Use an isolated QA root for tests. Never delete personal Application Support data,
SDKs, backups or receipts as cleanup without specific authorization. Close test
apps/guests and remove task-created target/cache/temporary bundles after handoff.
Keep the user's main app and their active sessions unless stopping them is part
of the agreed task.

Use a concise commit message, for example `fix: preserve display focus` or
`docs: explain first device setup`. Do not add AI `Co-Authored-By` trailers.
Coding agents must leave changes uncommitted unless the user explicitly requests
a commit; a completed edit is not permission to commit automatically.

## Release and reporting

Follow [Releasing](docs/development/RELEASING.md) for version/tag promotion. Record visible
changes under [Unreleased](CHANGELOG.md); do not invent publication dates.
For sensitive reports, use [Security](SECURITY.md). Regular issues should include
a reproduction and redacted diagnostics, never account credentials or device disks.
