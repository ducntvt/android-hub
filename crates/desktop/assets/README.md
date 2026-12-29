# Android Hub logo

The blue and teal hummingbird is the Android Hub pictorial mark. The canonical
vector is `android-hub.svg`. Keep its transparent background, white eye and wing
highlight when exporting the 1024 × 1024 sidebar image.

```sh
rsvg-convert -w 1024 -h 1024 -o crates/desktop/assets/android-hub.png crates/desktop/assets/android-hub.svg
```

The desktop embeds the checked-in PNG. Main, Develop and Performance QA use
`scripts/build-android-hub-icon.sh` to generate macOS icon sizes from this same
PNG and package `AndroidHub.icns`. Normal builds need no SVG renderer.

## Binary dependency notices

`THIRD-PARTY-NOTICES.txt` is a release resource, not cache. It records the resolved
macOS ARM64 Cargo graph and license/copyright texts from crate archives or the
upstream URLs recorded alongside them, plus font/protocol/runtime attribution.
The first lines bind the snapshot to Cargo.lock. When dependencies change,
regenerate metadata with `cargo metadata --locked --format-version 1
--filter-platform aarch64-apple-darwin`, inspect the resolved packages and
packaged/upstream notices, and update the snapshot and lock hash together.
Do not merely replace the hash without reviewing changed components.
