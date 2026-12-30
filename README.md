<p align="center">
  <img src="crates/desktop/assets/android-hub.png" width="96" alt="Android Hub logo">
</p>

# Android Hub

[Windows x64 and ARM64 previews and build instructions (Tiếng Việt)](docs/guides/WINDOWS.vi.md)

**Run two Android devices side by side on an Apple Silicon Mac.**

**English** · [Tiếng Việt](README.vi.md) &nbsp; | &nbsp; [Download the latest release](https://github.com/ducntvt/android-hub/releases/latest) · [Setup guide](docs/guides/SETUP.md) · [Changelog](CHANGELOG.md)

Use Android apps on your Mac in one window. Create a phone or tablet, then open
one device or use two side by side. Each keeps its own apps, accounts and settings
between sessions.

> **After v0.5.0** · In source builds, expand **Advanced settings** to tune
> performance and **SDK setup → Paths and details** to edit SDK or Java paths.
> In v0.5.0 these fields appear directly in device settings and SDK setup.

![Android Hub overview](docs/assets/screenshots/overview.png)

## Install on macOS

Release builds require **Apple Silicon and macOS 15 or later**.
You need access to the private [ducntvt/android-hub](https://github.com/ducntvt/android-hub) repository to download the app or clone the source.

1. Open [GitHub Releases](https://github.com/ducntvt/android-hub/releases/latest) and download the **DMG**.
2. Open the DMG, drag **Android Hub.app** to **Applications**, then launch it from there.
3. Set up the SDK and Java as described below. Skip this step if Hub already detects both correctly.

The `.app.zip` contains the same app. Each release includes `INSTALL.txt` and `SHA256SUMS`.
Builds are ad-hoc signed and have no Apple notarization, so Gatekeeper may prevent the app from opening.
You can also build from source.

## Mirror a Samsung phone over USB

Use Android SDK Platform-Tools and a USB data cable. No AVD or separate scrcpy
installation is required.

1. On the phone, open **Settings → About phone → Software information**. Tap
   **Build number** seven times and confirm on the phone.
2. Enable **Developer options → USB debugging**. Connect the unlocked phone
   and approve debugging only for a Mac you trust.
3. Select the phone in the sidebar and click **Start mirroring**. Click the
   picture to tap and type basic ASCII, drag to swipe, scroll with the wheel
   and right-click to go back. Stop ends the stream without shutting down Android.
4. Use the split layout for a phone on the left and an emulator on the right.
   Click a screen to direct keyboard input to it. Select an emulator in the
   sidebar to change the right pane. Use **⋯ → Show emulators** to leave USB mode.

In device settings, **Native** requests the current resolution and **Smooth**
caps the long edge at 1920 px. **Auto** tries native first and can retry with a
1920 px cap on video startup failure. Changes to frame rate, bitrate or stay-awake
settings restart the stream. Settings last for the current Hub session.

Hub runs a temporary scrcpy-server 5.2 over ADB for one phone at a time
(H.264, up to 60 fps, default 12 Mbps, no audio). Use the bottom controls for
manual clipboard transfer from the Mac, PNG screenshots, rotation, volume or
APK selection. Verify the file and target before confirming installation.
Clipboard synchronization is off. Disable USB debugging when finished.
Protected content may be black. If detection fails, check the cable, debugging
authorization, Samsung USB policy and the default local ADB server.

## Create your first Android device

Starting with v0.7.0, Hub checks for Android tools and Java before you create your first
device. Android Studio is optional. The v0.6.0 release still requires
[manual setup](docs/guides/SETUP.md).

| Component    | What you need                                                                                               |
| ------------ | ----------------------------------------------------------------------------------------------------------- |
| Android SDK  | Android Emulator, Platform-Tools and Command-line Tools (latest)                                            |
| Java         | Java 17 or later for ARM64. Hub uses Android Studio’s bundled JBR by default.                               |
| System image | Google Play ARM64 for your chosen Android version. You can download it during device creation.              |
| Free space   | At least 12 GiB at device creation. Allow extra space for image downloads and extraction, apps and backups. |

1. **Prepare the environment.** Choose **Review** for each license and accept it if you agree.
   Choose **Set up Android** to see download progress. Hub verifies the tools and opens device creation.
   For existing tools, choose **Verify and use** if prompted.
2. **Choose a configuration.** Press **⌘N**, name your device, choose **Phone** or **Tablet** and select Android 12–16 (default 16).
   To switch Android versions later, create another device.
3. **Create and start.** If the image is installed, choose **Create device**. Otherwise, review the download size and license before choosing **Download and create**.
   Select **Start** if the device is stopped. Sign in to Google Play inside Android as needed.
4. **Run two devices together.** Create another device, choose **Split view** (⌘2) and select a device for each side. Press **⌘1** to return to a single device.

## Everyday controls

| Task                      | How to do it                                                                                                                                          |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Find and control a device | Press **⌘F** to search. Click the screen you want to control before typing, dragging, swiping or scrolling.                                           |
| Enter Unicode text        | Copy text on your Mac, send the clipboard to the selected device, then long-press the Android text field to paste. Direct typing supports ASCII only. |
| Adjust volume             | Use the speaker buttons below each device to lower, raise or toggle sound. Drag the volume slider in Android for larger adjustments.                  |
| Install an app            | Choose **Install APK…** and open a single `.apk` file. XAPK, split APKs and APK updates to installed apps are unsupported.                            |
| Tune performance          | Stop the device before changing CPU, RAM, resolution, orientation or the FPS limit. Tablets default to 2560 × 1600.                                   |
| Manage storage            | Open **SDK setup** to inspect installed Android versions and remove unused Hub-managed images once all references are cleared.                        |

Each screen fits the window automatically. Hub supports English and Vietnamese with light, dark and system themes.
App compatibility, Google Play availability and actual frame rates depend on the app, system image and Mac.
Choosing 90 or 120 FPS sets a requested limit. Key mapping, multi-touch, cloning and live snapshots are unavailable.

## Updates and device data

Hub stores device disks, the device registry, preferences, backups and logs in
`~/Library/Application Support/Android Hub/`, separate from the app and source checkout.

- **Update Android Hub.** Hub checks GitHub Releases once at startup. To check again, open **Hub settings → Check for updates**. Back up devices first. For a writable installation in Applications, **Update now** downloads the official ZIP, checks its SHA-256 against GitHub and verifies the bundle signature. Hub stops devices, replaces the app after exit and reopens it. If the new app fails to start, Hub attempts to restore the previous version. Gatekeeper can block ad-hoc builds. Linked or development builds offer a manual DMG download instead. Versions before 0.4.0 cannot read a device list containing tablets.
- **Restore a backup.** The destination device must still be registered and stopped, with a compatible SDK and system image. **Deleting a device is permanent.** Choosing **Back up first…** only creates a backup.
- **Quit normally.** Hub stops its registered engines before exiting. Force Quit or a crash may leave Android running.

For connection checks, logs and recovery steps, see [troubleshooting](docs/guides/SETUP.md).
Keep the data directory intact when resolving SDK or build errors.

## For developers

<details>
<summary>Build from source on Apple Silicon</summary>

[Configure GitHub access](docs/development/GITHUB.md) and install Xcode Command Line Tools
(`xcode-select --install`), [Rust via rustup](https://www.rust-lang.org/tools/install) and Python 3.11 or later.
You can compile Hub without the Android SDK or Java.

```bash
git clone https://github.com/ducntvt/android-hub.git
cd android-hub
rustup toolchain install 1.96.1 --profile minimal --component rustfmt --component clippy
bash scripts/check.sh
bash scripts/build-android-hub.sh
open 'Android Hub.app'
```

The default build uses an optimized development profile. For a release build,
run `bash scripts/package-release.sh`. The script writes the app, ZIP and DMG to `dist/v<version>-macos-arm64/`.
Use `ANDROID_HUB_ROOT` to isolate test data as described in the [setup guide](docs/guides/SETUP.md).

Hub uses radb with the local Google ADB server for boot checks, diagnostics, display
settings, scrolling and APK uploads. You can cancel an upload before installation
starts. Hub refuses to replace an installed package. Set `ANDROID_HUB_ADB=cli` to
use the SDK client instead. Custom ADB server settings also select the CLI.
Upload progress and cancellation require the native client.

</details>

<details>
<summary>CI and releases</summary>

On Apple Silicon, run `bash scripts/install-mac-ci.sh` once per clone to check
and package feature and develop commits before pushing. GitHub runs the Android
helper checks for develop and keeps macOS checks for main PRs. Rust is pinned in `rust-toolchain.toml`. Pushing a regular `v*` tag
validates its version, main ancestry and changelog, reruns CI, then publishes a
release with verified app ZIP, DMG, install notes and checksums. See [release preparation](docs/development/RELEASING.md) before tagging.

For local packaging alongside main CI, see [local release instructions](docs/development/RELEASING.md).
Preview with `./scripts/release.sh 0.5.0`. Adding `--ship` on develop commits release
metadata, pushes, opens and merges the checked PR, then publishes from the Mac.
Tags created this way only run tag validation on GitHub.

</details>

[Documentation](docs/README.md) · [Development](docs/development/DEVELOPMENT.md) · [Architecture](docs/development/ARCHITECTURE.md) · [Roadmap](docs/product/ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Report a security issue](SECURITY.md)

The repository owner controls access and redistribution. This project grants no general open-source license.
[Third-party components](THIRD_PARTY_NOTICES.md) retain their own licenses.
