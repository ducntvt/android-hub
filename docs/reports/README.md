# Reports and QA evidence

[Documentation](../README.md) · [Story status](../stories/README.md) · [Open validation work](../product/ROADMAP.md#cần-kiểm-chứng)

Reports describe the revision, device and workload tested. Check each report’s
scope before applying its conclusions to a later build.

See the [Windows feasibility study (Tiếng Việt)](infrastructure/windows/README.vi.md)
for Windows MSVC checks and the proposed emulator validation plan.

| Area | Start with | Supporting evidence |
| --- | --- | --- |
| [Android](android/) | [Android 12–16 qualification](android/versions/android-versions-qualification-20261118.md) · [USB mirroring](android/usb/usb-mirror-20261223.md) | [APK](android/apk/) · [Display](android/embedded/) · [Orientation](android/orientation/) · [Lifecycle](android/lifecycle/) · [Quit](android/stop-on-quit/) |
| [Performance](performance/) | [Cold boot](performance/cold-boot/cold-boot-20261215.md) · [Boot detection](performance/cold-boot/boot-detection-20261215.md) · [ADB](performance/adb/radb-p5-20261223.md) · [Rendering](performance/p2-rendering-20261215/README.md) | [MMAP](performance/p4-mmap-20261216/README.md) · [QEMU](performance/p4-qemu-20261216/README.md) · [Metrics](performance/metrics-collection/) |
| [SDK and Java](sdk/) | [Native setup](sdk/sdk-java-native-20261116.md) · [SDK selection](sdk/sdk-selection/empty-native-20261116.md) | [Installer metadata](sdk/sdk-installer/) · [Downloads](sdk/sdk-download/) · [Recovery](sdk/sdk-assembly-crash/) |
| [Interface](ui/) | [User validation](ui/ui-refresh/ui-user-validation.md) · [UX reviews](ui/ux/) | [Input](ui/input/) · [Clipboard](ui/clipboard/) · [Scrolling](ui/ui-scroll/) |
| [Infrastructure](infrastructure/) | [Creation](infrastructure/creation/) · [Backup](infrastructure/backup/) · [Restore](infrastructure/restore/) · [Removal](infrastructure/removal/) | [Storage](infrastructure/storage/) · [Packaging](infrastructure/packaging/) · [Source audits](infrastructure/maintenance/) |
| [QA](qa/) | [Hub coverage](qa/hub/mvp-coverage.md) · [Engine research archive](../archive/engine-research/README.md) | [Historical measurements and logs](../archive/engine-research/evidence/) |

## Adding a report

Choose the relevant area and keep the report, raw measurements, screenshots
and logs together. Use a new directory for a new run. Preserve the original
filenames inside an existing evidence set. Use relative links so that a report
can be read alongside its artifacts.

Follow the [measurement guide](../development/METRICS.md) for new traces.
Check logs, paths and captures for private information before sharing.
