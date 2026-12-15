#!/bin/bash
# Keep the hook local to this clone and preserve any existing hook manager.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -sm)" == 'Darwin arm64' ]] || { echo 'Requires an Apple Silicon Mac' >&2; exit 1; }
if git config --get core.hooksPath >/dev/null; then
    echo 'Custom core.hooksPath in use. Integrate scripts/pre-push.sh with your hook manager.' >&2
    exit 1
fi
hooks="$(git rev-parse --git-common-dir)/hooks"
mkdir -p "$hooks"
hook="$hooks/pre-push"
if [[ -e "$hook" || -L "$hook" ]]; then
    if [[ -f "$hook" && ! -L "$hook" && -x "$hook" ]] && cmp -s scripts/pre-push.sh "$hook"; then
        echo "Already installed: $hook"
        exit 0
    fi
    echo "Existing hook left unchanged: $hook" >&2
    exit 1
fi
install -m 755 scripts/pre-push.sh "$hook"
echo "Installed $hook"
