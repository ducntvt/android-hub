# Versions and releases

Android Hub releases in private `ducntvt/android-hub` contain source, release notes,
an Apple Silicon app ZIP, a DMG, `INSTALL.txt` and `SHA256SUMS`. Repository access is
required. SDKs, Java, Android images, devices and accounts are never bundled.

For a private release, test both update discovery and asset access from the
installed app. [The updater](../../crates/desktop/src/app/releases.rs) makes requests
without GitHub CLI credentials. Browser access alone does not prove the updater
can download the ZIP. If access fails, use an authorized browser session to
download the DMG from [Releases](https://github.com/ducntvt/android-hub/releases).

## Version policy

Use `MAJOR.MINOR.PATCH`, optionally a prerelease such as `-beta.1`; build metadata
(`+...`) is not supported. During `0.x`, increment patch for compatible fixes and
minor for feature batches or incompatible changes. Never move or reuse a published
tag. Describe data/image compatibility explicitly.

`Cargo.toml` workspace version is canonical; `Cargo.lock` records the workspace
package versions. Both app plist version fields use the numeric Cargo version.
Prerelease labels remain in Cargo, tag and asset names. The independent metrics
tool is versioned separately. `CHANGELOG.md` supplies release notes.

## Local release on Apple Silicon

Local publishing requires the packaging tools below, GitHub CLI authenticated for
`ducntvt/android-hub`, and a writable Git origin. The Mac starts its own checks during `--ship`.
Keep the Mac awake until the command finishes.

From a clean `develop` synchronized with `origin/develop` and containing
`origin/main`, finish the feature work and commit the user-facing notes under
`## Unreleased`. Set `VERSION` to the intended unused Cargo version without the `v` prefix before running any example.

```bash
./scripts/release.sh "${VERSION:?Set VERSION first}"
```

The default preview is offline. It prints the metadata files and notes, checks
local tags and refuses empty notes or a stale dependency notice digest. Use
`--prepare` to write the changes for review without committing. The script uses the earlier of the local and UTC calendar dates for release notes and updates only the workspace version, three first-party lock
entries, notice digest and changelog. If you prepare separately, commit and
push those changes for review before running the following command.

```bash
./scripts/release.sh "${VERSION:?Set VERSION first}" --ship
```

This authorizes all release steps. The script checks origin and version conflicts,
commits any required metadata, pushes develop, opens a PR into main, waits for
the macOS and Android PR checks and merges the checked head. It leaves the
current checkout on develop. The merged tree must match the reviewed tree.

If the prepared PR is already merged, start from a clean synchronized main
checkout with no release tag yet and use this command instead.

```bash
./scripts/release.sh "${VERSION:?Set VERSION first}" --publish
```

Both publishing modes build the exact main commit in a temporary clone while
GitHub checks main. They reuse the local Cargo target directory and remove the
temporary app and installers on exit. Existing root app and dist files stay intact.
Publishing requires successful push CI for that SHA, unchanged main and verified
checksums. Each CI wait allows about one hour. The annotated tag subject ends
in `[local-release]` so GitHub validates the tag and skips duplicate checks and
publishing. The Mac uploads the four assets to a draft before publishing it.
Ordinary annotated tags still use the hosted workflow below.

If interrupted, inspect the branch, PR, local and remote tags and draft before
retrying. Resume an open PR through review. After merge use `--publish` only if
no tag or draft exists. If the tag already exists, inspect any draft and recover
manually from the exact tagged source. Never force-move tags. A local tag with
the special subject will not start hosted publishing on retry.

## Run macOS CI on the release Mac

The owner starts local
checks with `--ship` after reviewing the changes on develop. This is
self-hosted CI using the GitHub commit status API. It requires no service,
second repository or GitHub Actions runner registration.

To test the committed HEAD without releasing it, use the following command. The rehearsal uses no GitHub
API, creates no tags and publishes nothing. It ignores uncommitted changes.

```bash
./scripts/mac-ci.sh
```

During `--ship`, the release script verifies the merge tree and main SHA,
then posts `android-hub/trusted-mac` as pending for that SHA. It runs the
same tests, Clippy, formatting, documentation and bundle checks as hosted
macOS. It reports success or failure to GitHub. The owner needs commit
status write access. Full local logs stay on the Mac.

The debug check and release packaging use separate temporary clones,
with two Cargo build jobs each. The Mac runs Rust tests serially to reduce
contention during lock tests. The checks reuse `target/mac-ci` across
runs. Both builds run with the invoking account's permissions. Review
code, dependencies and scripts before release. Keep the Mac awake.

On a push to main, hosted Linux reads the owner's commit status for about
20 seconds before starting hosted macOS. A pending check extends the wait
to about 50 minutes. A failed local check blocks publication. A delayed
signal can result in both local and hosted checks running. Hosted Linux
always verifies the Android helpers. PRs into main, ordinary release tags
and manual workflows keep hosted macOS. For feature branches and develop,
install the [local pre-push checks](../../CONTRIBUTING.md).

Use `--ship --hosted` to leave macOS CI on GitHub for a new merge.
`--publish` waits for the existing main push CI and avoids starting a
second local check. After an interruption inspect the SHA and status
before retrying. If a failed status remains, fix the cause and ship a new
reviewed commit. Never mark failed checks successful by hand.

## Packaging

```bash
bash scripts/package-release.sh
```

Requires an Apple Silicon Mac, Rust pinned by `rust-toolchain.toml`, Xcode command
line tools and Python 3.11+. It builds `cargo build --release --locked`, targets
macOS 15.0 and places verified outputs in `dist/v<version>-macos-arm64/`:

- `Android Hub.app`: local app bundle.
- `Android-Hub-v<version>-macos-arm64.app.zip`: the app bundle for downloading.
- `Android-Hub-v<version>-macos-arm64.dmg`: same app, Applications shortcut and notes.
- `INSTALL.txt` and `SHA256SUMS`.

Existing output directories are refused; move a previous package aside deliberately
before rebuilding the same version. Temporary staging is removed on exit. Packaging
checks architecture, bundle version/signature, system-only dynamic dependencies,
DMG integrity, mounted app and extracted ZIP contents, then verifies checksums.
It does not launch Hub or boot guests. Retain requested release deliverables. Follow [Desktop QA](DEVELOPMENT.md#desktop-qa)
for branch builds to preserve the main app.

These personal builds are **ad-hoc signed, not Developer ID signed or notarized**.
Gatekeeper may block downloaded copies. Do not represent them as Apple-approved
or ask users to disable system-wide protection. Users may build from source.
The minimum deployment target is 15.0, not certification of every macOS release.
Fresh-machine SDK installation and game performance remain separately qualified.

## Hosted release preparation on develop

1. Synchronize with `main`, finish the changes and set the intended Cargo version.
   If changing version, refresh workspace entries with
   `cargo metadata --format-version 1` and inspect the lockfile diff. A version-only
   bump changes the three first-party packages; verify the third-party graph is
   unchanged before updating the notice snapshot's lockfile digest.
2. Move release notes from Unreleased into exactly one nonempty dated section,
   e.g. `## [0.1.0] - 2026-11-19`. Keep Unreleased for later changes. Future dates,
   duplicate sections, empty notes and a Cargo/tag mismatch block publishing.
3. Run applicable local checks and package validation; review architecture,
   dependencies, notices and compatibility. Use disposable data for any UI smoke.
4. Open a PR to `main`, wait for CI and merge preserving history. The workflow
   includes macOS checks/build and Android helper reproducibility.

## Hosted publishing by tag

Tag the intended clean commit already merged to `main`. Publishing requires an
explicit user request; routine implementation does not create a tag automatically.

```bash
git switch main
git pull --ff-only origin main
git status --short
# Substitute the intended, unused Cargo version.
tag="v${VERSION:?Set VERSION first}"
git tag -a "$tag" -m "Android Hub $tag"
python3 scripts/release.py validate "$tag"
git push origin "$tag"
```

The [release workflow](../../.github/workflows/release.yml) validates the tag/Cargo
match, main ancestry and dated notes, then runs the shared CI workflow. Only after
checks pass does its macOS publish job build and verify the release assets. It
creates a draft with ZIP/DMG/checksums/install notes, then publishes that draft.
Prerelease tags are marked prerelease and not latest. No app store submission,
Apple signing credentials or PAT is needed; publishing uses `GITHUB_TOKEN` with
`contents: write` only in that job. Actions are pinned to commit SHAs.

Hosted releases are built from the tagged source on CI; a local build validates
the packaging path but can differ byte-for-byte due to SDK/toolchain host details,
signing and container timestamps. Use the checksums attached to that release.

## Failure, retry and cleanup

Validation/check/build failure does not publish a release. Failed uploads may leave
a draft; inspect/delete that incomplete draft explicitly before rerunning the same
unchanged tag. The workflow refuses to overwrite an existing release, including a
draft. Never force-move a published tag: source fixes need a new version and tag.
The publish job removes its disposable app/build directories even after failure.

After publication, merge `main` back into `develop`. Hotfixes also merge back.
Checking out an old source tag does not roll back Android disks, registry, SDKs or
images. Back up stopped devices before incompatible changes. GitHub branch/tag
protection depends on the account plan; workflows alone do not enforce it.
