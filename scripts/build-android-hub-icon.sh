#!/bin/bash
# Build the icon from this checkout, even when the installed main app is older.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
output="${1:?Expected output .icns path}"
icon_work="$(mktemp -d "${TMPDIR:-/tmp}/android-hub-icon.XXXXXX")"
trap 'rm -rf "$icon_work"' EXIT
mkdir "$icon_work/AndroidHub.iconset"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$root/crates/desktop/assets/android-hub.png" \
        --out "$icon_work/AndroidHub.iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$root/crates/desktop/assets/android-hub.png" \
        --out "$icon_work/AndroidHub.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icon_work/AndroidHub.iconset" -o "$output"
