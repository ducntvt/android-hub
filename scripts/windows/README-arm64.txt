Android Hub for Windows 11 ARM64 | Native preview

This build is for Windows on Arm. Local Android emulators and system image
downloads are disabled. The Android SDK tools in this preview are x64.
Use a physical Android device and an ADB server running on this PC.
Physical device support has not been verified on Windows ARM hardware.

Install Android SDK Platform-Tools, enable USB debugging on your device,
and run adb devices from the platform-tools folder. Confirm the computer
on the device, then open Android Hub. The default SDK is
%LOCALAPPDATA%\Android\Sdk. ANDROID_SDK_ROOT can override it.

The preview is unsigned. Verify the package against SHA256SUMS.txt.
Data is in %LOCALAPPDATA%\Android Hub. Set ANDROID_HUB_ROOT before launch
to use another dedicated directory. Use Settings > Apps to remove the app.
Uninstalling leaves Hub data and the SDK in place.
