# Third-party components and provenance

Android Hub is currently a private project; no general open-source license has
been selected for its original code. Repository access and sharing are controlled
by its owner. This document does not change any third-party license.

## Checked-in protocol

`crates/infrastructure/proto/emulator_controller.proto` carries the copyright
notice **2018 The Android Open Source Project** and an **Apache License 2.0** header.
Keep that header with the file. The license text is available from
[Apache](https://www.apache.org/licenses/LICENSE-2.0).

## Inter

The sidebar wordmark and notification cards use the unmodified Regular, Medium,
SemiBold and Bold TTF files from [Inter 4.1](https://github.com/rsms/inter/releases/tag/v4.1).
The [bundled notices](crates/desktop/assets/THIRD-PARTY-NOTICES.txt) include the
copyright and SIL Open Font License 1.1.

## Cargo dependencies

The app uses Iced/wgpu, Tokio, Tonic/Prost, objc2, rfd, serialization, hashing,
compression and other transitive libraries. Resolved versions are recorded in
root `Cargo.lock`; metrics has a separate lockfile. Dependency source packages
retain their own license/copyright files. This page is a provenance overview,
not a license grant for any third-party component. Release bundles additionally
include a [dependency notice snapshot](crates/desktop/assets/THIRD-PARTY-NOTICES.txt)
for the resolved macOS ARM64 graph (conservatively including build/test packages).
It retains packaged/upstream notices, authors, repository locations and embedded
font attribution. The release packager rejects a snapshot with a different
Cargo.lock hash. Re-review it when dependencies or embedded assets change.

The Windows x64 preview includes the [Windows dependency supplement](crates/desktop/assets/WINDOWS-NOTICES.txt).
It builds the OpenH264 decoder from the source distributed with openh264-sys2.
The Windows SDK plan and system images are derived from the same saved Google
metadata as the macOS catalogs.

### Local Metal callback patch

Both `metal` and `wgpu-hal` use [block 0.1.6](https://docs.rs/crate/block/0.1.6).
The workspace patches it with [vendor/block](vendor/block/) under the
[MIT license](vendor/block/LICENSE). The original crates.io archive SHA-256 is
`0d8c1fef690941d3e7788d328517591fecc684c084084702d6ff1641e993699a`.

The local library uses the [Apple Blocks runtime](https://github.com/apple-oss-distributions/libclosure/blob/main/Block_private.h)
stack class symbol by address, declares its storage as 32 pointers, and spells
out the C ABI. This avoids Rust's `uninhabited_static` diagnostic. The reduced
manifest omits the original Objective-C test helper, which was absent from the
published archive. Run `cargo test --locked -p block` on macOS for the upstream
examples and the local callback lifetime test. Remove the patch once both
consumers resolve to compatible upstream code, then refresh the lock and notices.

## Android tools and system images

Android Emulator, Android SDK components, Google Play system images and Java are
installed separately. The repository does not distribute those binaries or device
data. Their own terms apply. The bundled SDK plan records package metadata and
license text for explicit review; it does not represent accepted user consent.
Do not remove SDK/license notices or include an accepted-consent state in source.

## Project assets and helpers

- The logo's source/export/provenance are described in [assets](crates/desktop/assets/README.md).
- Java input/connectivity helper source and embedded DEX are maintained together;
  regeneration scripts are in `scripts/`.
- Historical AVO research is recorded in the docs. AVO is not an active dependency
  and its engine/source checkout is not shipped in this repository.

The snapshot is for the current private binary release; it is not a blanket audit
for future dependencies, modified assets or additional platforms. Packages without
a standalone license file are identified in the snapshot and retain their declared
license text or source notice.

## USB mirroring

The unmodified [scrcpy-server 5.2](https://github.com/Genymobile/scrcpy/releases/tag/v5.2)
by Genymobile and contributors is bundled in `crates/infrastructure/assets/scrcpy/`
under Apache-2.0, with the upstream LICENSE. Android Hub uses the corresponding
5.2 video protocol. Verify the release asset SHA-256 before replacing it.

`24c077cb675b72adfa759e9d46a561585201a999fba172e196de85c71aae7e56`
