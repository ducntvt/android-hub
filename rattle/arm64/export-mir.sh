#!/bin/bash
# The Linux compiler emits MIR for this module independently of the Apple toolchain.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -sm) != "Linux x86_64" ]]; then
    echo "Export requires x86-64 Linux. On Apple Silicon use ./check-host.sh --arm64-probe." >&2
    exit 1
fi
compiler="$PWD/toolchain/rattle/build/rattle"
core="$PWD/toolchain/rattle/library/core/src/lib.rt"
[[ -x $compiler && -f $core ]] || { echo "Missing bootstrapped Rattle toolchain" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$compiler" interface --crate-name core --library-crates core --output "$work/core.rti" \
    --codegen-output "$work/core.rtc" "$core" >&2
"$compiler" mir --crate-name hub_port --output "$work/port.rtm" \
    --interface "$work/core.rti" --codegen-interface "$work/core.rtc" src/port.rt >&2
test -s "$work/port.rtm"
cat "$work/port.rtm"
