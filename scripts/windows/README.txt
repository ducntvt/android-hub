Android Hub for Windows x64 | Preview

Run AndroidHub.exe after extracting the portable ZIP, or use Setup to
install for your account. Close Android Hub before installing an update.
The preview is unsigned. Verify the package against SHA256SUMS.txt.

Use a Windows 11 PC with an Intel or AMD processor. Enable virtualization
in firmware and Windows Hypervisor Platform in Windows Features, then restart.
https://developer.android.com/studio/run/emulator-acceleration

Open SDK settings to select the Android SDK and Java 17+ x64 or review
the managed setup. Install a Google Play x86_64 image for Android 12–16.
Allow space for the SDK, images and at least 12 GiB free per new device.
Run emulator.exe -accel-check in the SDK emulator directory to check WHPX.

The default SDK is %LOCALAPPDATA%\Android\Sdk. ANDROID_SDK_ROOT can override it.
ANDROID_HUB_JAVA_HOME can select a JDK or JRE directory containing bin\java.exe.
Data is in %LOCALAPPDATA%\Android Hub for both packages. Set ANDROID_HUB_ROOT
before launch to use another dedicated directory. Do not reuse a macOS data
directory or an Android Studio AVD directory. Removing the program preserves
your data and SDK. Use Windows Settings > Apps to remove the installed version.

For graphics issues, open PowerShell in the app folder and run
$env:ICED_BACKEND='tiny-skia'
.\AndroidHub.exe

Guest boot, hardware acceleration, physical device control and live updates
require validation on Windows hardware. Back up important data separately.
