#!/bin/bash
# Run only a locally selected commit. No daemon or inbound job queue.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
[[ "$(uname -sm)" == 'Darwin arm64' ]] || { echo 'Requires an Apple Silicon Mac' >&2; exit 1; }
[[ $# -le 1 ]] || { echo 'Usage: scripts/mac-ci.sh [commit-sha]' >&2; exit 1; }
sha="${1:-$(git rev-parse HEAD)}"
[[ "$sha" =~ ^[0-9a-f]{40}$ ]] || { echo 'Expected a full Git SHA' >&2; exit 1; }
work="$(mktemp -d -t android-hub-ci)"
trap 'rm -rf -- "$work"' EXIT
export RUST_TEST_THREADS=1 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="$root/target/mac-ci" CI=true PYTHONDONTWRITEBYTECODE=1
unset GH_TOKEN GITHUB_TOKEN GH_ENTERPRISE_TOKEN GITHUB_ENTERPRISE_TOKEN
git clone --quiet --local --no-hardlinks --no-checkout "$root" "$work/src"
cd "$work/src"
git checkout --quiet --detach "$sha"
[[ "$(git rev-parse HEAD)" == "$sha" ]]
echo "Running macOS checks for $sha"
bash scripts/check.sh
app="$work/Android Hub.app"
bash scripts/build-android-hub.sh --output "$app"
codesign --verify --deep --strict "$app"
plutil -lint "$app/Contents/Info.plist"
python3 scripts/release.py verify-bundle "$app/Contents/Info.plist"
echo "macOS checks passed in ${SECONDS}s for $sha"
