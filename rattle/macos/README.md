# Android Hub Rattle on macOS

The standalone experimental application runs on Apple Silicon with macOS 15 or
later. It links the Rattle-generated port, screen, frame and device objects
with a SwiftUI window and a C runtime for ADB device lists. Its build and
executable do not require Cargo, rustc, or a running Linux VM. The repository's
original Rust application remains separate.

## Build

Use the `hub-port-mir` artifact from the same revision of the Rattle Linux
workflow. The macOS job also publishes an ad-hoc signed app in the
`Android-Hub-Rattle-macOS` artifact. This is a development build without
notarization or automatic updates.

From the repository root with Xcode and Python 3 installed, choose a new
output directory. The build verifies all four MIR modules through C first.

```sh
rattle/macos/build.sh /path/to/extracted-mir /path/to/new-output
```

The app uses `ANDROID_HOME` or `~/Library/Android/sdk`. Install platform-tools,
the emulator, latest command-line tools and an ARM64 image in Android Studio.
Use the bundled Java runtime or provide JAVA_HOME. Launch the app, choose
**New device**, select an installed image and a profile, then press Play.
Select a connected device to begin capture. Enable split view and select a
second device to compare them. Click or drag inside a frame to send input.
The menu on each display offers APK installation and recent logcat output.

The private data root defaults to `~/Library/Application Support/Android Hub Rattle`.
Use a fresh `HUB_RATTLE_ROOT` for disposable tests. Do not point it at an
existing Android Hub or Android Studio data directory. The app stops its own
emulator children on exit. It never imports the original registry. Devices
already available through ADB can be viewed or controlled when selected.

## Verification

`--smoke-test` checks the window and exits. `--test-pair` requires a disposable
root and creates two new AVDs, selects them, waits for frames in the two panes
and exits. A separate command-line probe creates one guest, verifies its AVD
name, sends Home and a tap and captures two screenshots. Each test leaves its
AVDs in the chosen root. Run one test at a time.

```sh
rattle/macos/build.sh /path/to/extracted-mir /path/to/new-probe --probe
HUB_RATTLE_ROOT="$(mktemp -d)" /path/to/new-probe/probe
```

## Coverage

The native path currently uses ADB PNG snapshots. The frame rate depends on
the guest and ADB. The original high-rate display stream, full SDK installer,
backup/restore, updates, existing user data and all settings have not been
ported. The C runtime owns a resizable array of serial strings. It does not
implement arbitrary Rattle standard-library String and Vec methods. The MIR
reader accepts the supported scalar entry points and internal value layouts
only. This is a test build, not a replacement for the main application.
