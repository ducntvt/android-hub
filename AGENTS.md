# Android Hub build cleanup

Keep one persistent app, `Android Hub.app` at the repository root, for the latest
verified build of `main`. Preserve it when working on other branches.
Keep `/Applications/Android Hub.app` linked to that bundle so Finder opens the
latest verified main build without keeping a second copy.

After each requested develop build, install the verified preview as
`/Applications/Android Hub Develop.app` with bundle ID `local.androidhub.develop`.
Use the QA launcher with `ANDROID_HUB_ROOT` set to
`$HOME/Library/Application Support/Android Hub Develop`. Preserve this directory
across updates. Set the display name, copy the icon and notices, record the
develop commit in Info.plist, sign and verify the bundle, and refresh its macOS
LaunchServices registration. Keep these two Applications entries stable.
Do not replace a running app or install a feature build over either entry.

For branch testing, build with `cargo build --locked -p android-hub` and package
that binary in a fresh task-specific temporary directory. The default
`scripts/build-android-hub.sh` output overwrites the main app, and the QA script's
CLI copies that main app. To test branch code with isolated data, call
`package(destination, source, window_size)` from `scripts/build-android-hub-qa.py`
with `target/debug/android-hub` as the source.

After testing, close the test app and verify it exited. Remove the temporary
branch app, duplicate installers and disposable build artifacts before handoff.
Keep the installed develop preview. Keep other previews only on explicit request.
Keep the user-requested `/Applications/Android Hub QA.app` for P0 testing
until the feature is complete and merged. Remove only the matching QA bundle
(`local.androidhub.qa.p0`) at that point, after confirming it is not running.
Apply the same retention rule to `/Applications/Android Hub QA P1.1.app`
(`local.androidhub.qa.p11`). Preserve its separate Android Hub QA P1.1 data.
Preserve `$HOME/Library/Application Support/Android Hub QA`, user sessions,
Android device data, registries, SDKs and backups.
