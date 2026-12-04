# 0061 — Use explicit Wireless debugging operations and transport-bound sessions

- **Status**: Proposed
- **Date**: 2026-11-25
- **Deciders**: Android Hub maintainer
- **Supersedes**: none; extends [ADR 0060](0060-physical-device-sessions.md)

## Context

[US-065](../stories/epics/E02-physical-devices/US-065-wireless-device-pairing.md)
adds Android 11+ Wireless debugging to the existing shared loopback ADB adapter.
USB and Wi-Fi can expose the same phone under different serials and transport IDs.
ADB is shared with Android Studio and other clients; closing a Hub viewer must not
kill ADB or disconnect another tool's transport. Pairing and connecting use different
ports. A server operation can complete after a client timeout or cancellation.

## Decision

Use bounded ADB smart-socket host queries for mDNS TLS service discovery, pair and
connect. No pairing code in subprocess argv, log output or configuration. Redact
secret-bearing Rust Debug implementations and discard raw server error text. Show
separate pair/connect destinations, masked code input and explicit submission.
Clear the code on submission, cancellation, panel close and app exit. Never enable
legacy adb tcpip or change phone Wi-Fi settings. Manual numeric LAN endpoint input
remains available when mDNS is unavailable; require an explicit port.

Keep USB/Wi-Fi as clearly labeled connection rows, retaining transport ID and
session generation for all actions. Do not merge devices by model name, migrate
pending input/APK confirmation to another IP, or automatically restart a viewer.
Probe metadata before permitting physical operations; reject emulator transports.
The same phone can be selected explicitly through either connection.

Hub disconnect closes its own stream/control sockets and cancels queued input.
Do not issue global host:disconnect (including endpoint-specific disconnect on the
shared ADB server): the server cannot prove exclusive ownership by Hub. Explain
that ADB pairing trust persists and can be revoked on the phone. No automatic
unpairing, shared server reset, connection replay or environment modification.

Cancel/timeout after submission is an unknown outcome, not proof of rollback.
Ignore obsolete UI completions and allow discovery to report the real connection.
Refresh mDNS only on explicit request; no per-frame commands or background pairing.

## Consequences

- Reuses the existing ADB daemon and scrcpy stream, without a new TLS or pairing
  implementation in Rust or an emulator SDK dependency.
- Native QA must cover simultaneous USB/Wi-Fi, endpoint changes, cancellation,
  stale confirmations and loss of Wi-Fi, plus a matched USB latency baseline.
- Discovery and auto-connect behavior of the shared ADB server remain external;
  Hub controls its own sessions, not another client's server-global connections.
- Draft: no feature completion or performance claim until US-065 evidence passes.

## Alternatives considered

- CLI adb pair with code in argv: rejected because process inspection can reveal
  the code and the CLI can restart a mismatched shared server.
- Automatic USB-to-Wi-Fi failover: rejected because pending writes/input could
  cross a connection-generation boundary without user intent.
- Endpoint-specific adb disconnect: affects all clients sharing that transport;
  use Hub-session disconnection instead.

## References

- [Android Wireless debugging](https://developer.android.com/tools/adb#connect-to-a-device-over-wi-fi)
- [ADB client host queries](https://android.googlesource.com/platform/packages/modules/adb/+/refs/heads/main/client/commandline.cpp)
