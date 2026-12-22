#!/bin/bash
# Usage: build.sh MIR_DIRECTORY NEW_OUTPUT_DIRECTORY [--probe]
set -euo pipefail
[[ $(uname -s) == Darwin && $# -ge 2 && ! -e $2 ]] ||
    { echo 'Expected a MIR directory and a fresh output path on macOS' >&2; exit 1; }
mir=$(cd "$1" && pwd)
mkdir "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
flags=(-target arm64-apple-macos15 -O2 -Wall -Wextra -Werror)
# Keep the shipping objects ARM64. Intel runners execute the same LLVM
# instructions as x86-64 for the C checks and cross-link the app with Xcode.
host=(-target "$(uname -m)-apple-macos15" -O2 -Wall -Wextra -Werror -Wno-override-module)
objects=()
for module in port screen frame device; do
    python3 -B ../arm64/mir.py "$mir/$module.rtm" > "$work/$module.ll"
    xcrun clang "${flags[@]}" -c "$work/$module.ll" -o "$work/$module.o"
    xcrun clang "${host[@]}" "../arm64/check_$module.c" "$work/$module.ll" -o "$work/check"
    "$work/check"
    objects+=("$work/$module.o")
done
xcrun clang "${flags[@]}" -c Runtime.c -o "$work/runtime.o"
python3 -B ../arm64/check_records.py "$mir/hub_records.rtm"
python3 -B ../arm64/records.py "$mir/hub_records.rtm" > "$work/records.ll"
xcrun clang "${flags[@]}" -c "$work/records.ll" -o "$work/records.o"
objects+=("$work/records.o")
for test in test_runtime.c test_strings.c; do
    xcrun clang "${host[@]}" "$test" Runtime.c "$work/records.ll" -o "$work/check"
    "$work/check"
done
xcrun clang "${host[@]}" test_stream.c "$work/frame.ll" -lcurl -o "$work/check"
"$work/check"
xcrun clang "${flags[@]}" -c Stream.c -o "$work/stream.o"
compile() {
    xcrun swiftc -swift-version 5 -target arm64-apple-macos15 -O -module-cache-path "$work/cache" \
        -import-objc-header Hub.h Android.swift Fleet.swift Stream.swift "$1" "$work/stream.o" -lcurl "$work/runtime.o" "${objects[@]}" -o "$2"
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
icon="$work/Hub.iconset"
mkdir "$icon"
for size in 16 32 128 256 512; do
    sips -s format png -z "$size" "$size" "$app/Contents/Resources/android-hub.png" --out "$icon/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -s format png -z "$double" "$double" "$app/Contents/Resources/android-hub.png" --out "$icon/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icon" -o "$app/Contents/Resources/Hub.icns"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
file "$app/Contents/MacOS/HubRattle" | grep 'Mach-O 64-bit executable arm64'
xcrun nm "$app/Contents/MacOS/HubRattle" > "$work/symbols"
for name in valid_port display_density is_tablet frame_pixels frame_fits device_state remember; do
    grep -q " T _hub_${name}$" "$work/symbols"
done
