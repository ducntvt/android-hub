# US-064 — USB functional qualification, 2026-11-20

Status: functional acceptance approved by the user; cleanup completed 2026-11-25.
**Not a performance qualification.**

## Scope decision

After reviewing Hub CPU and native scrcpy results, the user chose “Chốt chức năng,
tách tối ưu hiệu năng sang US riêng”. CPU/FPS optimization, three matched
120-second runs and the 600-second soak move to
[US-069](../stories/epics/E02-physical-devices/US-069-physical-rendering-performance.md).
The original budgets are not relabelled as passed. Camera was separately waived;
optical input-to-visible latency remains unmeasured. No performance claim is made
for other phones, OEMs or displays.

## Environment and method

- Samsung SM-G996B, Android 15, direct USB to Apple M2 / 16 GB RAM.
- macOS 27.0.1 (26A434); external display 3840×2160 selected by the user, internal
  Retina 2560×1600. Trace shows external display intervals around 16.67 ms;
  precise display mode/refresh was not independently qualified.
- ADB 37.0.1-15733141, protocol 1.0.41; pinned scrcpy server 5.0.1.
- H.264, 576×1280 encoded output, 8 Mbps, cap 60 FPS, audio off; deterministic
  offline `local.androidhub.inputqa` animation. No game/account benchmark.
- Release candidate starts from US-063 Preview 20261120.4. Native reference from
  the [official scrcpy v5.0.1 release](https://github.com/Genymobile/scrcpy/releases/tag/v5.0.1),
  archive SHA-256 `33611e51977a8289e2e124b220f727895181ef2eb9060e0987a4dc2db9cf0d6b`.
- CPU/RSS collector checks explicit PID/start-time/executable identity. Viewer plus
  its owned VideoToolbox XPC decoder are summed. CPU is `ps` averaged utilization,
  100% = one core; RSS may double-count shared pages and excludes GPU memory.
  Decoder ownership was checked through the viewer's launchctl namespace.

## Diagnostic results, not acceptance passes

| Run | Duration / samples | Mean CPU, one core | Peak summed RSS |
| --- | --- | --- | --- |
| Hub existing renderer | 120 s / 120 | 35.305% | 93 MiB |
| Experimental reusable texture + timer | 120 s / 120 | 34.608% | 141.281 MiB |
| Native scrcpy, Metal + VideoToolbox interop | 120 s / 120 | 26.8925% | 107.5 MiB |

Only one phone encoder was present at each preflight; QA emulators were stopped.
Earlier interrupted/dual-viewer collections were excluded. Preview was found open
again after the first Hub trial, without its own phone encoder, and closed with
user consent during the early experimental trial. Thus foreground/occlusion and
recent CPU history are limitations of these diagnostic comparisons. The user
explicitly positioned the native reference on the external display, foreground
and unoccluded, before its collection.

scrcpy's last 120 buffered FPS log windows averaged 60.258, range 54–92. Their
boundaries are not synchronized exactly to CPU sampling and do not prove optical
scan-out. Metal traces showed 373 Hub presentation requests over 10.812 seconds
(existing path), 425 over 10.579 seconds (experiment). Requests, global display
surface counts and Iced image selection are **not actual presented FPS**. No
attributable actual-present measurement was established.

Both Hub and the native reference exceed the original 25% CPU target. A stack
sample showed repeated image-atlas GPU allocation/upload. The experimental texture
path did not establish qualified benefits and increased observed RSS; it and its
timer change were removed from the delivered code. US-069 retains these findings
for a controlled follow-up. No three-run aggregate or soak result is claimed.

## Functional evidence

Prior evidence below is explicitly identified; it is not relabelled as a US-064
rerun. Production session/input paths were unchanged by the discarded experiment.

| Case | Evidence / outcome |
| --- | --- |
| USB discovery and reconnect | US-058/062 native Samsung; US-064 observed disconnected state, retained row, reconnect to a new transport, no automatic stream restart. |
| Unauthorized / offline | US-058 parser/socket/state fixtures. Native RSA reset/offline injection on the personal phone was not performed. |
| Video and input | US-059/060 native Samsung including real trackpad. US-064 native click/drag/wheel: Down=2, Up=2, Moves=2, Held=false, V=-10.00. |
| APK, clipboard, interrupted writes | US-061 native Samsung and isolated AVD; no new destructive interrupted-install test in US-064. |
| Phone + emulator | US-062 native pinned-slot/reconnect evidence; US-064 simultaneously displayed Samsung fixture and Android 16 QA A. |
| Lock/wake, helper failure, Quit | US-063 native lifecycle/release evidence. US-064 Quit closed its stream before a QA binary update. |
| Emulator-only regression | Created QA A/B through Hub, both booted to Home; native picker/confirmation installed fixture only into A. Two-slot click/drag/wheel on A: Down=2, Up=2, Moves=1, Held=false, V=-10.00. B stayed on Home. Stopping A left B running; A restarted successfully. |
| Native uninstall with phone connected | Confirmed only disposable QA bundle/root in uninstall plan, executed via UI while phone stream existed. QA bundle/root and both QA AVDs were removed; Samsung remained authorized and its fixture still installed. External SDK, Latest and Preview remained present. |

## Verification and handoff

Final source excludes the experimental renderer/timer. `scripts/check.sh` passed:
312 Rust tests, 38 Python tests, fmt, Clippy with warnings denied, shell and docs
checks (25 existing Rust ignores). Java fixture compiled and installed successfully.
Collector now accepts a bounded 600-second duration; five collector tests include
simulated completion. Fixture benchmark keeps only its foreground window awake
and accepts 1–660 seconds; no device lock setting changes.

Release bundle metadata/runtime and strict ad-hoc signature verification passed.
Preview **20261120.5**, product version unchanged **0.2.0**, was installed and opened
successfully with its existing data. Latest remains untouched. QA and native
scrcpy viewers were closed. All 49 owned US-064 temporary entries and both Cargo target directories were
removed (51 paths total). At the 2026-11-20 handoff no QA/baseline process remained; the new Preview was
opened. No screenshots or personal content are retained.

Phone cleanup completed 2026-11-25 after USB reconnection. The exact fixture
package path matched the installation from this session. Targeted uninstall of
`local.androidhub.inputqa` returned `Success`; a subsequent package-path lookup
returned no package. No personal app or device setting was changed.
