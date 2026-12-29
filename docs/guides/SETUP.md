# Setup and troubleshooting

English · [Tiếng Việt](SETUP.vi.md)

Install Hub using the [README](../../README.md). The SDK and system images are
downloaded separately for virtual devices. For an existing phone, see
[USB mirroring](#usb-mirroring).

## 1. Prepare Android SDK and Java

Hub offers setup when a new workspace lacks tools. Use
**⌘N → Set up Android** to return after choosing **Later**. Hub looks for a configured,
managed or standard SDK, then checks for ARM64 Java 17+ including JBR, managed Java,
`JAVA_HOME`, macOS and Homebrew installations.

Review each license and accept it if you agree. **Set up Android** downloads missing
Java (Eclipse Temurin 21 in `managed-java/`) or prepares a separate SDK toolset
in `managed-sdks/` for an incomplete SDK. Both together take about 636 MB to download.
Cancel and retry to reuse the SDK cache. An interrupted Java download starts over.
Hub verifies and saves the tools, then opens the device form. Google Play images
are separate. Fresh installation and boot on a clean Mac still need validation.

For manual installation, use Android Studio's SDK Manager.

| Component | Expected location/package |
| --- | --- |
| Android Emulator | `emulator/emulator` |
| Platform-Tools | `platform-tools/adb` |
| Command-line Tools (latest) | `cmdline-tools/latest/bin/avdmanager` |
| Selected Google Play ARM64 image | Android 12/13/14/15/16 → API 31/33/34/35/36; `system-images;android-<API>;google_apis_playstore;arm64-v8a` |
| Java 17+ ARM64 | A Java home containing `bin/java`; Android Studio's bundled JBR is the default |

Default SDK: `~/Library/Android/sdk`. Default Java home:
`/Applications/Android Studio.app/Contents/jbr/Contents/Home`.
Review and accept SDK licenses yourself when prompted by SDK Manager.

Hub checks required files, nonempty payloads and executable permissions. These
checks do not prove a successful boot or that every app is compatible. Java is
needed to create devices; starting an existing device does not use avdmanager.

## 2. Select paths in Hub

Expand **Paths and details** at the top of **SDK setup** to edit either path. It opens automatically if verification fails.

Open **Hub settings → SDK setup**. With all devices stopped, enter the absolute
SDK path and choose **Verify and save SDK**. Enter the Java home and choose
**Verify and save Java**. Java validation requires version 17+ ARM64 and probes
the SDK tools using temporary test data.

Settings are stored in `hub-settings.json` under the app data directory. An invalid
selection keeps the previous setting. Existing AVDs/archives prevent switching to
a different SDK; SDK migration is not implemented.

Environment overrides apply only to the launched process:

| Variable | Effect |
| --- | --- |
| `ANDROID_SDK_ROOT` | Overrides the saved SDK; prevents saving a different SDK while set |
| `ANDROID_HUB_JAVA_HOME` | First-priority Java override |
| `ANDROID_HUB_ROOT` | Overrides the app data directory, primarily for isolated QA |

Java preference order: `ANDROID_HUB_JAVA_HOME`, saved Java home, then
Android Studio's default JBR. Finder launches do not automatically inherit shell
startup-file exports. Prefer the settings UI for everyday use.

## 3. Create and use devices

1. Choose **+**, enter a name, select Android 12–16 (default 16), and review configuration.
2. Create directly if the image is ready; otherwise review **Download and create**,
   size and license consent, then download. Select the device and start it.
3. Sign in to Google Play directly in Android if needed.
4. Create another device and select **2 devices** to control both in one window.

Each device starts clean. Accounts and apps are not copied between devices. Device
creation requires at least 12 GiB free on the AVD filesystem; this is an admission
threshold, not reserved space or a guarantee of room for future apps.

Stop the device to change orientation. Expand **Advanced settings** for CPU, RAM, supported resolutions and FPS. Collapsing it preserves unsaved edits. Available FPS limits
are 15/30/60/90/120, default 30. Actual FPS may be lower. Start with a modest
limit and increase only after checking host load and display refresh rate.

Closing Hub normally stops registered engines; failed shutdown keeps Hub open for
retry. Force Quit/crash cannot run that cleanup. Stop devices through Hub before
changing data or SDK configuration.

## Android versions and images

Android 12/13/14/15/16 map to API 31/33/34/35/36. Android 12L, previews,
x86 images and Android 17+ are outside this catalog. Install only the versions
you need. Devices share tools and image files, while keeping separate writable disks.

Version selection exists only in the creation form. Existing devices keep their
version, revision and image fingerprint, including after restart and restore.
To use another Android version, create a new device; there is no in-place upgrade
or downgrade. Older registries receive a metadata-only migration with a saved
original; unresolved images stay unresolved instead of being assigned Android 16.

For a missing image, **Download and create** reviews a single image package and
requires its license consent. Cancellation preserves the form/cache; retry does
not create a second device. The image needs remaining download bytes plus 6 GiB
extraction headroom, 12 GiB guest headroom and a 256 MiB reserve. Hub checks again
before publishing and creating. It does not silently update a shared emulator or
replace an existing image revision.

**Hub settings → SDK setup → Android versions** shows installed images, allocated
size and references. Removal is available only for verified Hub-managed images
with no device, backup, archive or pending-operation reference. A stopped device
still counts. External SDK images are read-only here. Removal keeps downloaded
archives; it does not uninstall the shared tools or delete device data. An interrupted
removal requires an explicit retry. Do not share Hub's private managed SDK between
independent data roots or manage it manually with another tool.

If an external SDK manager changes a bound image, Hub blocks operations that need
that identity. Restore the original image/revision; changing the device's version
field is not a recovery procedure. Play Store presence does not guarantee account,
app or service compatibility on every Android version.

## Data, backups and removal

The default data root is `~/Library/Application Support/Android Hub`, independent
of the checkout. Under it are:

| Path | Purpose |
| --- | --- |
| `hub-profiles.json` | Registered device configuration |
| `hub-settings.json` | SDK/Java choices |
| `ui-language`, `ui-appearance` | Hub presentation preferences |
| `emulator-avds/` | Device disks and metadata |
| `backups/` | Verified offline backups |
| `<device-id>.log` | Engine output |

Backup/restore requires stopped devices, compatible SDK/image fingerprints and
sufficient disk space. Restore keeps previous data in `.previous-*` for recovery;
there is no general UI cleanup for every retained copy. The current restore UI
requires the destination device to remain registered.

Use the device row's **⋯ → Delete device…** for permanent deletion. Review the
confirmation. **Back up first…** does not automatically delete afterward. Old
archives are available in Hub settings for restore/removal. Deleting a device does
not delete shared SDK/image files or its separate backups.

Never delete the whole data root as a remedy for SDK, display or build errors.
Copying only `userdata` is not a complete Hub backup.

## Managed SDK installer

Hub has a pinned SDK manifest with package/license review, explicit consent,
download progress, cancellation, retry/resume, checksum verification and assembly.
The first-run wizard can install Java. The separate manual SDK review below
requires an existing Java installation. Full clean-Mac qualification is tracked
in [US-025](../stories/US-025-managed-sdk-installer.md).

In **SDK setup → Review SDK installation**, review licenses, select consent and
start setup explicitly. Opening the review alone downloads nothing. Consent is not preselected or retained across review closure.

Canceled downloads retain partial data. A corrupt/unresumable cache can be reset
per package after confirmation; old data is quarantined rather than silently
removed. Download admission requires remaining archive bytes plus 6 GiB headroom;
extraction checks space again. Completed SDKs appear under **SDKs prepared by Hub**
and are selected only after explicit verification. Existing device/SDK compatibility
gates still apply. There is no UI to delete/undo all quarantine data.

## Recovery and logs

Interrupted device creation leaves a receipt. Ready metadata may be registered on
recovery if it still matches; incomplete files are retained. If creation succeeded
but refresh failed, refresh/reopen Hub rather than immediately creating a duplicate.
Do not force-overwrite AVD metadata.

A missing `target` in `config.ini` is allowed when the image path, ABI and
flavor are valid. If present, `target` must match the image API. Keep the SDK
and data directory intact when investigating a conflict.

Select a device and click **Logs** at the bottom left of the device workspace to open or close the panel.
**Emulator** shows the end of the current engine log even after the device stops.
With the device running and ADB connected, choose **Crash** for the Android crash
buffer or **Logcat** for recent system and app events. The panel reads up to
200 recent lines (64 KiB) every three seconds while open. Use **Pause** to
inspect a snapshot and **Copy** to copy its contents. Review private data before
sharing. Hub does not save a copy of Logcat to disk.

Before starting an engine, a log of at least 8 MiB rotates to `.log.1`; Hub keeps up
to three rotated logs. It does not truncate a running session's log, which can grow
beyond that size. Copy logs you need before subsequent launches rotate them away.

## Troubleshooting

| Symptom | Next step |
| --- | --- |
| Clone says not found/access denied | Authenticate the GitHub account invited to the private repo; see [GitHub](../development/GITHUB.md) |
| Build cannot find compiler/SDK tools | Check Rust toolchain and `xcode-select -p`; Android SDK is not required just to build Hub |
| Device creation fails | Verify SDK/Java, free disk space and environment overrides |
| Display disconnects | Retry status; if necessary, stop that device in Hub and start it again |
| One Android app reports an HTTP error | Run the guest connectivity check; a successful probe does not prove all services work |
| Dock shows a generic icon | Rebuild to refresh bundle registration, then reopen the app when convenient; do not reset Android data |

For a report, include tag/commit, macOS/chip, SDK/image version, steps and a redacted
error summary. Do not attach credentials, tokens or full device disks.

### Emulator audio cuts out

If Android repeatedly logs `pcm_writei failed`, pause playback for 10 seconds and resume.
To route emulator audio through scrcpy to the default Mac output, run the Rust
helper in Terminal. Lower headphone volume and replace
`emulator-5588` with the Hub emulator serial from `adb devices`.

```bash
"/Applications/Android Hub.app/Contents/MacOS/android-hub" --emulator-audio emulator-5588
```

The helper defaults to the Android Hub data directory. Set `ANDROID_HUB_ROOT`
to use another data directory. It runs separately and saves no audio.
For quiet output, append `--boost` after the serial to amplify weak signals
and limit peaks. Add `--levels` to see the output peak each second. A steady
zero indicates silence even when the frame count is increasing.
Press `Ctrl+C` to restore the emulator route.

## USB mirroring

Enable USB debugging, connect a data cable and authorize this Mac on the phone.
Select the phone and choose **Start mirroring**. If it is missing, check the USB
policy, cable, authorization and local ADB server. For a connection that fails
at native resolution, try **Smooth** (1920 px long edge). Protected content can
appear black. **Stop** ends the stream. Disable USB debugging when finished.
See [USB test coverage](../reports/android/usb/usb-mirror-20261223.md) for hardware limitations.

## Isolated QA

Follow [Desktop QA](../development/DEVELOPMENT.md#desktop-qa) to package the current branch
with its own data directory. Do not move a populated QA directory because AVD
metadata contains absolute paths.

## Uninstall

Open **Hub settings → Environment and data → Uninstall Android Hub…** before
deleting the app in Finder. Wait for any active write/download to finish or cancel
it first. Review the exact paths and allocated sizes. Optionally select **Keep
backups**, then type `DELETE` and confirm. Changing the backup option clears the
confirmation. Devices are stopped before a helper is prepared; Hub then closes
before deletion begins. Other Hub/Android processes block uninstall.

Only the running app in `/Applications/Android Hub.app` or
`~/Applications/Android Hub.app` and the default Application Support data root
are eligible. Development checkouts, arbitrary data overrides and translocated
app copies are refused. Isolated temporary QA bundles support this flow for tests.
External SDKs/Java, Android Studio, source, downloaded DMGs and other app copies
are retained. Keeping backups leaves only `backups/` at its original location;
restoring still requires compatible SDK/images. Allocated size is an estimate,
not guaranteed reclaimed space on APFS.

No administrator elevation or automatic retry is performed. If cleanup fails
after Hub exits, a text report opens and remains in the helper's private temporary
directory; some confirmed data may already have been deleted. The app is removed
last, but a failure during that step can also leave a partial bundle. If a crash
leaves `uninstall-pending.json`, normal mutations remain blocked for inspection;
do not delete unrelated paths or restart the helper blindly. Deleting the app in
Finder does not trigger this workflow and leaves its data behind.
