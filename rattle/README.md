# Android Hub in Rattle

The [native Apple Silicon build](macos/README.md) uses Rattle MIR, LLVM, a
small C runtime and SwiftUI. It can create isolated AVDs from installed images,
connect to ADB and show two Android screens. It does not use the original
registry or require the Rust host demo.

The goal is a standalone Rattle application for Apple Silicon. The domain library
covers profiles, Android image metadata and creation requests. The infrastructure
library checks creation prerequisites, validates registries and allocates profiles
in memory. The caller supplies a timestamp in milliseconds and a sequence number.
The lifecycle module checks ADB transport and boot identities, ignores stale
PID or retry results, and stops polling at completion or the two-minute limit.
The caller resets elapsed time on retry. Shutdown takes callbacks for process
control and reports progress for every registered running device.

The backup module compares sorted file inventories and checks device and image
bindings. It requires canonical relative file names, rejecting repeated separators
and dot components even where a filesystem would normalize them. The recovery
module plans rollback or commit acknowledgement for restore, removal and undo.
It never executes a plan. The caller must validate journal paths and archive
identity, hold the device lock, confirm the engine is stopped, reject symlinks,
hash actual files and verify SDK, AVD and image locations independently.

The SDK module checks decoded package IDs, stable revisions, destinations,
archive URLs and sizes, the emulator dependency and the Android 12–16 image
catalog. The caller must still validate the document schema, dependency structure,
licenses and checksums. A standalone image requires a separate check against
the installed emulator. Storage estimates include block rounding for copies,
cached download bytes and separate or shared SDK and data filesystems.
These checks never download packages, accept licenses or reserve disk space.

The APK module builds arguments for one verified guest and checks ADB's
success response. The caller resolves the file and supplies fresh PID and
device observations. Connectivity and CPU/RAM parsers reject samples spanning
different boots. The log module keeps the last 200 lines within a 64 KiB input
window and plans three generations of archives at the 8 MiB threshold. These
modules do not invoke ADB, read devices or rotate files.

The display module validates RGBA geometry and byte counts, computes frame
intervals and retry delays, and keeps only the latest frame token. When adaptive
rendering is enabled, the host forwards minimization changes. Six hidden frames
within 250 ms request stream suspension. Restoring the image stream alone must
keep the input session intact. The touch module maps the displayed rectangle to
the physical panel in all four rotations. Reset the pointer on device, input
generation, focus epoch or rotation changes. The host still handles gRPC, pixel
buffers, GPU rendering, window events and delivery of input to Android.

The desktop library computes window and viewport sizes, tracks the selected
device in single and split view, and routes pointer presses, keyboard shortcuts
and modal focus. The host supplies registered profiles, running ID/PID pairs and ready
display sessions. Check presses before delivery and apply them only on success.
An input epoch change tells the host to release held input. A discard request
must be confirmed before retrying navigation. The host owns the settings draft,
dialog actions, native windows and event loop.

The Rattle libraries do not need Cargo. The Rust workspace is the behavioral reference.
The original application still owns the existing registries, serde field names and defaults. Do not open live
registries with the experimental code.

## Run the demo

`//demo:hub_demo` uses all three libraries in one command-line program. It
allocates two simulated profiles, opens a split view in memory and maps a
press to the second panel. It then replaces the input generation and checks
that stale input is rejected. It needs no SDK, guest, window server or ADB.

After a successful Linux run, download the `hub-demo-linux-x86_64` artifact
from GitHub Actions. Unzip it and run these commands in an empty directory
containing the archive on x86-64 Linux with AVX2.

```sh
tar -xzf hub-demo-linux-x86_64.tar.gz
sha256sum -c SHA256SUMS
./hub_demo
```

Both check scripts run the demo and compare its stdout with
[`demo/expected.txt`](demo/expected.txt). The Linux script runs the Rattle
binary at `bazel-bin/demo/hub_demo`. The host script runs a temporary Rust
build of the same sources.

## Local comparison on macOS

Run `./check-host.sh` from here with the Rust workspace dependencies cached.
It stages temporary copies of the .rt sources, removes the dialect directives
and runs the tests with rustc against the original domain crate. This checks
the common subset of both languages. A host-only test also decodes the bundled
SDK install plan and image catalog and runs them through the package checks. It cannot check Rattle syntax, library
availability, proof obligations or the generated Linux executable.

## Apple Silicon experiment

Run `./check-host.sh --arm64-probe` to link one LLVM-generated ARM64 predicate
into the temporary Rust demo and compare it against the reference validator.
See the [backend investigation](arm64/README.md) for results and limitations.

## Native Rattle tests on Linux

Use an x86-64 Linux host with AVX2. Follow the
[upstream bootstrap instructions](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)
with 32 GiB RAM. From this directory, link the root of that upstream checkout
(the folder containing both antt and rattle) and run Bazelisk as bazel.

```sh
ln -s /absolute/path/to/anthropics-rattle toolchain
./check-linux.sh --bootstrap  # install musl target and build a missing compiler
./check-linux.sh              # subsequent runs with the existing compiler
```

The Linux script builds all three libraries and runs their test targets. The libraries
use Rattle's Rust dialect except for the port, screen, frame and device modules. There are no functional
correctness proofs yet.

The macOS release requires an ARM64 backend, Mach-O output, macOS runtime and
native API integration. Validate a minimal macOS window and emulator frame
before replacing the Rust renderer or changing packaging.

## GitHub Actions

Pushes affecting this directory or the Rattle workflow on branch `rattle`
trigger [Rattle Linux](../.github/workflows/rattle.yml). The workflow tests the three
libraries and saves the tested Linux demo for 14 days. It does not package a macOS app.

The compiler job uses the upstream bootstrap functions at `RATTLE_REV`.
Review `ci-bootstrap.sh` against upstream `rattle/bootstrap.sh` whenever
changing that revision. The final executable is cached only after stages
4 and 5 compare equal. A separate job restores it and runs the Bazel tests.

The standard runner has less RAM than the upstream bootstrap recommendation.
The first attempt limits parallel AnTT work to three processes. If the
compiler reaches 310 minutes, the job fails and attempts to cache the build
directory. Check the cache save log before choosing **Re-run failed jobs**.
A retry restores the latest available checkpoint for the same revision.
Stage 1 can reuse completed evaluations. Later incomplete stages restart.
Cache eviction, disk pressure or memory exhaustion can still prevent progress.
