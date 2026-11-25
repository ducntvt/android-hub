# USB display clarity — 2026-11-25

## Change

Added Native capture (max_size=0), 16 Mbps for Native/1920px, actual decoded
resolution, and a 1:1 viewing mode based on the macOS window scale. Move/resize
refreshes the scale; the global zoom controls exit 1:1. Fit remains the default.
The active view combines status, removes repeated setup guidance and reduces its
reserved vertical space from 300 to 220 logical points (260 in mixed workspace).
The existing linear image sampler is unchanged: no evidence yet establishes it
as the source of the user's clarity complaint. No CPU sharpening was added.

## Verification

- Workspace tests: 311 passed, 25 ignored. Initial sandbox failures (socket and
  fixture permissions) passed on the authorized unsandboxed rerun.
- cargo fmt, workspace/all-targets Clippy with -D warnings, docs and diff checks passed.
- Release Preview 20261125.1 built, ad-hoc signature verified, installed over the
  existing Preview; Preview data and Latest were retained.
- Native UI smoke check on connected SM-G996B: selected Native / 60 FPS, received
  1080 × 2400; switched to 1:1, back to Fit, enlarged the window. Stream continued,
  controls and actual-size label remained visible. No APK installed for this check.
- Preview left open in Fit for user evaluation. Temporary packaging and build
  outputs cleaned; the separately requested test APK folder is retained.

## Limits

This verifies capture and layout, not a measured sharpness improvement or an FPS
claim. No matched-size scrcpy comparison, cross-monitor scale transition, latency
measurement or performance qualification was run. US-069 remains outstanding.
1:1 requires scrolling for a tall image on a 1080p monitor. Native may consume more
resources and the encoder may downsize on failure; use the actual-size label.

See [setup](../SETUP.md#usb-display-clarity) and
[Vietnamese setup](../SETUP.vi.md#độ-rõ-của-màn-hình-điện-thoại-usb).

## Follow-up: remove 1:1 (Preview 20261125.2)

User rejected 1:1 as impractically large. Removed its controls, messages, host-scale
tracking and state-only test. Normal Fit/zoom remains; removing the extra toolbar
also frees 48 logical points for the phone (reserved height now 172 / 212 in split).
Native capture and 16 Mbps are retained. This is a usability correction, not a
claim that the downsampling quality issue is solved. The verification above refers
to build 20261125.1; follow-up checks are recorded separately below.

Follow-up validation: 121 desktop tests passed in release profile; formatting,
docs and diff checks passed. Release Preview 20261125.2 installed and signature
verified. Native observation confirmed the active stream fits the workspace and
has no 1:1 toolbar. The user had started a stream at 576 × 1280; no interaction
with their game was performed. Preview remains open for the user.

## Follow-up: side toolbar (Preview 20261125.3)

Wide single-device view moves navigation/clipboard/APK/stream info/Stop beside
the image, with a separator before Stop. Status is in the header; hovering its
subtitle shows the connection label. Info is an on-hover tooltip, not a pinned
click-open panel. It reports decoded dimensions/codec and explicitly labels
FPS/bitrate as requested limits. Split/narrow/short views use a horizontal bar.
No controls overlay the Android image; source resolution and input routing are
unchanged. Normal wide Fit now reserves only the 40-point outer padding vertically.

Validation: 121 desktop tests passed in release profile, formatting/docs/diff
checks passed, release bundle signature verified. Native UI smoke check verified
vertical toolbar, stream info (1080 × 2400, requested 30 FPS / 16 Mbps), split-view
horizontal fallback, Stop and restarting the stream. Returned to wide single view
and left Preview open for the user. No in-game buttons were operated. Temporary
build/bundle/log files cleaned; no commit created.
