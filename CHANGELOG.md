# Changelog

User-facing changes for Android Hub. Tags use `vMAJOR.MINOR.PATCH`;
see [Releasing](docs/development/RELEASING.md).

## Unreleased

## [0.11.0] - 2026-12-29

- Added an optional emulator audio route for macOS. Run `"/Applications/Android Hub.app/Contents/MacOS/android-hub" --emulator-audio emulator-5588` in Terminal with your running Hub emulator's serial. Use `--boost` for quiet audio or `--levels` to check peaks. Press Ctrl+C to disconnect. USB phone mirroring still uses video only.
- Fixed dropped keystrokes when typing immediately after clicking an emulator screen or when macOS sends empty text with a printable key.
- Reduced repeated work when showing device names, suggesting a new device name, and listing Android images and backups.
- Java overrides now use only `ANDROID_HUB_JAVA_HOME`. If you previously set `P0_JAVA_HOME`, rename it in your launch environment or save the Java path in SDK setup.
- Existing virtual devices and image bindings need no migration. Back up stopped devices before updating.

## [0.10.0] - 2026-12-23

- Mirror and control one Android phone over USB directly in Hub. Enable USB debugging and authorize the Mac on the phone. Video supports up to 60 fps. Audio streaming is not included.
- Use split view to work with a phone and an emulator side by side. Click either screen to direct keyboard input to it.
- Choose Auto, Native or Smooth video, capture screenshots and send clipboard text to the phone manually.
- Hub now shares ADB monitoring across devices and supports cancelling APK uploads.
- Existing virtual devices and system image bindings need no migration. Back up stopped devices before updating.
- The macOS app is ad-hoc signed. Gatekeeper may block downloaded builds.

## [0.9.0] - 2026-12-18

- Choose Gundam in Hub settings for an RX-78-2 cockpit theme with a navy sidebar, device status lights and a hexagonal workspace.
- Hub now shows port numbers for devices with duplicate names and prevents conflicting renames.
- Installing an APK through Hub no longer replaces an installed package.
- Hub waits for the first display frame before accepting input, retries stalled display connections and finds running emulators even on Macs with long process lists.
- Undoing device removal leaves fewer stale archive entries. Hub preserves records of interrupted removals for recovery.
- Existing devices and system image bindings need no migration. Back up stopped devices before updating.
- The macOS app is ad-hoc signed. Gatekeeper may block downloaded builds.

## [0.8.0] - 2026-12-17

- Android Hub checks for stable releases at startup and in Hub settings. On writable installations in Applications, choose **Update now** to download and verify the update, stop devices and restart Hub. Development and linked builds offer a manual DMG download.
- View Android CPU and memory usage in device diagnostics. Dialog buttons now use consistent spacing and keyboard focus.
- Existing devices and system image bindings need no migration. Back up stopped devices before updating.
- This build is ad-hoc signed. Gatekeeper may block downloaded apps, including automatic updates. Hub attempts to restore the previous version if the updated app fails to launch.

## [0.7.0] - 2026-12-16

- First-run setup finds Java and Android tools, downloads missing dependencies after license review and opens device creation. Android Studio is optional.
- Track download progress, cancel setup or retry. Google Play images are still downloaded separately for the selected Android version.
- Existing device data and image bindings are preserved. An incomplete SDK with existing devices must be repaired in place. Full installation and boot on a clean Mac still need validation.

## [0.6.0] - 2026-12-16

- Open the device log panel to inspect emulator output, crash reports and
  Logcat without leaving the workspace.
- Cold starts spend less time waiting for Android readiness and retry the
  first display connection when the emulator port is still opening.
- Android screens stay centered after resizing or rotating. The startup
  spinner and tooltip edges are smoother.
- Look for the hummingbird icon in the Dock and sidebar. Notifications now
  pair status icons with clearer text and show device or file names separately.
- A more compact sidebar and creation form leave more room for Android.
  Return from SDK setup without losing your draft. Save and discard stay
  visible while scrolling through edited device settings.

- Shorter setup and workspace instructions in English and Vietnamese. Expand
  **Advanced settings** for device specifications or **Paths and details** in
  SDK setup to edit SDK and Java paths. Verification errors reveal the fields.

- Existing v0.5.0 device profiles, data and Android system images remain
  compatible. No migration is required. The experimental shared-memory
  display transport (MMAP) remains limited to debug builds.

## [0.5.0] - 2026-12-14

- Use the speaker buttons below each running Android device to lower, raise
  or mute and restore its volume. In narrow views the buttons move to a
  second row. Android may show its volume slider on the first press.
- Existing device profiles, data and Android system images remain compatible.
  No migration is required.

## [0.4.0] - 2026-12-14

- Keep keyboard input on the focused device when its view is rebuilt. Support
  spaces, shifted ASCII characters and additional editing keys. Use clipboard
  paste for Vietnamese text with diacritics and other Unicode input.
- Inset settings labels and expand icons from the hover background. Center the
  Stop confirmation and give Cancel and Stop equal widths and theme colors.
- Replace heavy outlines on focused close icons with a subtle accent tint in
  dialogs, notifications and side panels.
- Add a Tablet preset using existing Android images. New tablets default to
  2560 × 1600 with HiDPI density. Advanced creation also offers 1280 × 800.
- Older Hub versions cannot read a device list containing tablet profiles.
- Preserve native Android frame resolution instead of downscaling to 854 pixels.
- Always fit devices to their workspace and remove manual zoom controls. Check
  host DPI and usable screen area before Start and on window/display changes;
  recover oversized windows on smaller displays without changing Android settings.

## [0.3.0] - 2026-12-10

### Changed

- Simplify the workspace with compact History and zoom controls, on-demand search,
  focus mode, and a Start-only card for stopped devices. Remove the permanent footer
  and balance spacing around the device and navigation bar.
- Keep Stop beside its target device and use a power symbol to distinguish it
  from Single view and Android Recents. Retain device/session confirmation.
- Shorten English and Vietnamese notifications and help text. Show configuration
  first, with Data, Diagnostics and shortcut help available on demand; show Save
  and Discard only when settings have changed.
- Use clearer Single view / Split view controls and compact split-device selectors.
- Set Android display density and font size to the smallest Settings steps after
  each explicit Start. Attaching to an existing session and reconnecting preserve
  manual settings.

### Fixed

- Show startup and reconnect progress once inside the device canvas. Transient ADB
  transport failures during boot retry automatically instead of showing a premature
  error. Successful Start/Stop operations no longer produce redundant toasts.
- Preserve unsaved settings across focus/search changes, keep Stop bound to its
  confirmed device and session, and retain device names in backup/restore feedback.

### Compatibility and limits

- Existing devices, SDK settings, backups and Android images are retained; no data
  migration or dependency upgrades are included. An explicit Start now resets the
  guest's display and font sizes to the smallest steps.
- Apple Silicon, macOS 15 or later. Builds remain ad-hoc signed and are not notarized.
  Fresh-machine SDK installation and game performance remain separately qualified.

## [0.2.0] - 2026-11-19

### Added

- Explicit uninstall from Hub settings with path/size review, DELETE confirmation,
  optional backup retention and after-exit cleanup of the installed app and owned
  data. External SDKs/Java and source checkouts are preserved.

### Compatibility and limits

- Existing devices, SDK settings and backups are retained when updating; no data
  migration is required. Uninstall only deletes data after explicit confirmation.
- Uninstall supports the app in `/Applications` or `~/Applications` with the
  default Hub data directory. Other Hub/Android processes must be closed first.
- Apple Silicon builds remain ad-hoc signed, not Developer ID signed or notarized.
  Android SDKs, Java and system images are downloaded or selected separately.

## [0.1.1] - 2026-11-19

### Fixed

- Accept AVD configurations that omit the redundant `target` field when the
  Android image identity is verified; conflicting values remain rejected.

### Updating from 0.1.0

- Quit Android Hub, replace the app in Applications, then reopen it and create
  a new Android device. Existing SDKs, images and registered devices are retained.
- Files from failed creation attempts remain preserved for inspection; this patch
  does not automatically register or delete them.

## [0.1.0] - 2026-11-19

### Added

- Apple Silicon release app ZIP and drag-to-Applications DMG, with SHA-256 checksums.

- Choose Android 12–16 at device creation, with immutable image identity and optional image downloads.
- Installed-image inventory and guarded removal of unused Hub-managed images.
- API 31-compatible Android helpers and a separate CI helper-reproducibility job.
- macOS ARM64 CI and guarded source releases from version tags.

- Rust/Iced desktop workspace with independent Android devices and one/two embedded displays.
- Device creation/configuration, lifecycle management, confirmed deletion and existing archives.
- Android navigation, rotation, pointer/scroll input, explicit clipboard transfer and APK installation.
- Offline backup/restore, SDK/Java selection, managed SDK setup and guest connectivity checks.
- English/Vietnamese, system/light/dark appearance, settings and feedback panels.
- English/Vietnamese build/setup entry points and private source-release documentation.

### Changed

- Pinned Rust toolchain; app bundle versions now derive from Cargo automatically.
- Build scripts require Python 3.11+ for standard-library TOML metadata parsing.

- App data now lives directly in Application Support, independently of the source checkout.
- Metrics source moved to `tools/metrics`; the experimental runtime/bootstrap tools were retired.
- Rust modules and shared checks were reorganized; app icon registration refreshes after packaging.

### Compatibility and limits

- The old experimental runtime was deliberately reset on the owner's machine with authorization;
  this is not an automatic data migration available to other users.
- Current target: macOS Apple Silicon with Android Emulator Google Play ARM64 Android 12–16.
  Qualification and game limitations are recorded in the E01 reports.
- Prebuilt app ZIP/DMG target macOS 15+ on Apple Silicon. They are ad-hoc signed,
  not Developer ID signed or notarized; Gatekeeper may block downloaded copies.
- Packages contain only Hub; SDK, Java, Android images and device data are separate.
- Clean-machine managed SDK validation and native accessibility remain incomplete.
