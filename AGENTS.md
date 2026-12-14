# Android Hub build cleanup

Keep one persistent app, `Android Hub.app` at the repository root, for the latest
verified build of `main`. Preserve it when working on other branches.

For branch testing, build with `cargo build --locked -p android-hub` and package
that binary in a fresh task-specific temporary directory. The default
`scripts/build-android-hub.sh` output overwrites the main app, and the QA script's
CLI copies that main app. To test branch code with isolated data, call
`package(destination, source, window_size)` from `scripts/build-android-hub-qa.py`
with `target/debug/android-hub` as the source.

After testing, close the test app and verify it exited. Remove the temporary
branch app, duplicate installers and disposable build artifacts before handoff.
Keep a preview only when the user explicitly requests it. Preserve user sessions,
Android device data, registries, SDKs and backups.
