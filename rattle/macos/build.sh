#!/bin/bash
# Usage: build.sh MIR_DIRECTORY NEW_OUTPUT_DIRECTORY [--probe]
set -euo pipefail
[[ $(uname -sm) == 'Darwin arm64' && $# -ge 2 && ! -e $2 ]] ||
    { echo 'Expected a MIR directory and a fresh output path on Apple Silicon' >&2; exit 1; }
mir=$(cd "$1" && pwd)
mkdir "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
flags=(-target arm64-apple-macos15 -O2 -Wall -Wextra -Werror)
objects=()
for module in port screen frame device; do
    python3 -B ../arm64/mir.py "$mir/$module.rtm" > "$work/$module.ll"
    xcrun clang "${flags[@]}" -c "$work/$module.ll" -o "$work/$module.o"
    xcrun clang "${flags[@]}" "../arm64/check_$module.c" "$work/$module.o" -o "$work/check"
    "$work/check"
    objects+=("$work/$module.o")
done
xcrun clang "${flags[@]}" -c Runtime.c -o "$work/runtime.o"
python3 -B ../arm64/check_records.py "$mir/hub_records.rtm"
python3 -B ../arm64/records.py "$mir/hub_records.rtm" > "$work/records.ll"
xcrun clang "${flags[@]}" -c "$work/records.ll" -o "$work/records.o"
objects+=("$work/records.o")
for test in test_runtime.c test_strings.c; do
    xcrun clang "${flags[@]}" "$test" "$work/runtime.o" "$work/records.o" -o "$work/check"
    "$work/check"
done
compile() {
    xcrun swiftc -swift-version 5 -target arm64-apple-macos15 -O -module-cache-path "$work/cache" \
        -import-objc-header Hub.h Android.swift Fleet.swift "$1" "$work/runtime.o" "${objects[@]}" -o "$2"
}
if [[ ${3:-} == --probe ]]; then
    compile Probe.swift "$out/probe"
    exit
fi
app="$out/Android Hub Rattle.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
compile Desktop.swift "$app/Contents/MacOS/HubRattle"
cp Info.plist "$app/Contents/"
cp ../../crates/desktop/assets/android-hub.png "$app/Contents/Resources/"
cp ../../THIRD_PARTY_NOTICES.md "$app/Contents/Resources/"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
file "$app/Contents/MacOS/HubRattle"
