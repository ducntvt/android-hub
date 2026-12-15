#!/bin/bash
# Install a copy in this clone's hooks directory. Git supplies one line per ref.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
# The checks clone into a new repository. Do not leak Git's original index or refs.
unset $(git rev-parse --local-env-vars)
checked=" "
while read -r local_ref sha remote_ref remote_sha; do
    case "$remote_ref" in
        refs/heads/main) continue ;;
        refs/heads/*) ;;
        *) continue ;;
    esac
    [[ "$local_ref" != "(delete)" && "$sha" != 0000000000000000000000000000000000000000 ]] || continue
    [[ "$checked" != *" $sha "* ]] || continue
    echo "Checking $remote_ref on this Mac before push..."
    bash "$root/scripts/mac-ci.sh" "$sha" </dev/null
    checked+="$sha "
done
