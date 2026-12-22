# Android Hub Rattle on macOS

The standalone experimental application runs on Apple Silicon with macOS 15 or
later. It links the Rattle-generated port, screen, frame, device and records objects
with a SwiftUI window and a C runtime for ADB device lists. Its build and
executable do not require Cargo, rustc, or a running Linux VM. The repository's
original Rust application remains separate.

## Build

Extract `hub-port-mir` and `hub-records-mir` from the same Rattle Linux run
into one directory. The macOS job also publishes an ad-hoc signed app in the
`Android-Hub-Rattle-macOS` artifact. This is a development build without
notarization or automatic updates.

The Linux arm64 job also publishes `Android-Hub-Rattle-build-kit`, including
the five MIR inputs and source files needed to package the app. Extract the
tarball on a Mac, then run `bash rattle/macos/build.sh mir out` inside
`Rattle-Kit`. The kit can be built even when GitHub has no Mac runner.
On Intel the C checks use the host architecture and Xcode cross-compiles
the app for Apple Silicon.

From the repository root with Xcode and Python 3 installed, choose a new
output directory. The build verifies all five MIR modules through C first.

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
name, sends Home and a tap and checks PNG capture and live frame delivery during scrolling. Each test leaves its
AVDs in the chosen root. Run one test at a time.

```sh
rattle/macos/build.sh /path/to/extracted-mir /path/to/new-probe --probe
HUB_RATTLE_ROOT="$(mktemp -d)" /path/to/new-probe/probe
```

## Coverage

Guests launched by Rattle use host graphics and an authenticated local
EmulatorController screenshot stream. The longest image edge is capped at
1280 pixels. Each pane keeps only its latest frame and maps input to the
guest resolution. External devices and unavailable streams use ADB PNG
snapshots. Touch gestures still go through ADB on release.

The full SDK installer,
backup/restore, updates, existing user data and all settings have not been
ported. The compiled `remember` function uses String::new, push_str, Vec::push
and Vec::len on a native runtime with up to 1024 entries. Its private string
representation accepts up to 4096 bytes per string. ADB serials have a stricter
255-byte limit. The program uses the connection's ADB transport ID to address
commands, so queued input cannot target a later connection on the same port. The MIR
reader accepts the supported scalar entry points and internal value layouts
only. Use the main application for existing devices and data.
