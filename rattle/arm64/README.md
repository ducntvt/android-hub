# Apple Silicon backend investigation

## What ran on macOS

From the repository root on an Apple Silicon Mac with Xcode command line tools,
Python 3 and the project's cached Rust dependencies, run

```sh
./rattle/check-host.sh --arm64-probe
```

The experiment compiled [valid_port](../src/port.rt) into an ARM64 Mach-O
object and linked it into the simulated [desktop demo](../demo/src/main.rt).
The rest of the demo uses the existing Rust host build. All files produced by
the experiment live in a temporary directory. No device or installed app is used.

1. [predicate.py](predicate.py) parses a single pure function from source.
   It accepts one unsigned 16-bit argument, decimal constants, masks, unsigned
   comparisons and boolean conjunctions/disjunctions. Eager evaluation is safe
   here because there are no effects or potentially trapping operations.
   Unsupported syntax, including contracts and calls, stops compilation.
2. Apple Clang lowers the emitted LLVM IR with the macOS 15 ARM64 target.
   The C boundary uses a zero-extended 16-bit parameter and Boolean result.
3. [check_port.c](check_port.c) exercises the object independently of Rust.
   The temporary Rust workspace then replaces its copy of the predicate with
   a call to the same object. The standard host build remains unchanged.
4. The script runs the workspace tests, compares demo output byte for byte,
   checks the binary architecture and symbol, and verifies its local signature.

On macOS 27.0.1 with Apple Clang 21 and Rust 1.96.1, the C harness matched
65,536 inputs with 51 accepted. All 66 host tests and four parser tests passed.
The linked demo contained `_hub_valid_port` and matched the Linux demo fixture.
This is evidence for the calling convention and this function only. The
source translator does not run the Rattle frontend or carry its proof guarantees.

## Where the upstream port must change

The investigation used the exact compiler revision pinned in the Linux workflow,
[3237c149](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle).
Paths below are relative to that repository's `rattle/` directory.

| Layer | Evidence | Required change |
| --- | --- | --- |
| Target selection | `compiler/resolve/src/collect/options.rt` defines only `X64Linux`. `compiler/syntax/expand/src/conditions.rt` fixes target configuration. | Introduce a Darwin target and propagate it through configuration and target-specific caches. |
| Code generation | `compiler/backend/README.md` describes quick, optimizing and baseline generators sharing an x86 ABI. | Start from typed MIR with a narrow LLVM lowering. Reject unsupported operations, layouts, intrinsics and foreign calls. |
| Packaging | `compiler/backend/link/src/elf.rt` writes ELF segments and relocations. | Use Clang and the Apple linker for Mach-O objects, startup code, system libraries and signing. |
| Runtime | `compiler/backend/runtime/src/{linux,launch,thread,pages}.rt` uses Linux syscall numbers, stack layout and x86 registers. | Add Darwin memory, thread, TLS and I/O support before porting the allocating and printing demo. |
| Proof scope | `compiler/backend/refinement/README.md` defines correctness against an x86-64 Linux process model. | Treat the LLVM experiment as unverified. A Darwin guarantee would need separate target semantics and refinement work. |

## From Rattle MIR to LLVM

The Linux workflow runs [export-mir.sh](export-mir.sh) with the cached compiler
in parallel with the demo job. It uploads `hub-port-mir` before lowering, so the input
remains available if the decoder rejects a new layout. It cross-compiles
`port.ll`, `screen.ll`, `frame.ll` and `device.ll` into Apple Silicon objects, then runs the same LLVM IR on
x86-64 Linux against the C harness. The `hub-port-llvm` artifact contains the
IR and the Mach-O objects. The Linux check cannot verify the Apple calling
convention. To do that, extract `hub-port-mir` and run from the repository root
on Apple Silicon.

```sh
./rattle/check-host.sh --arm64-mir /path/to/port.rtm /path/to/screen.rtm /path/to/frame.rtm
```

Omit trailing files to test a subset. The frame harness checks 361 dimension
pairs, each with four pixel budgets and five RGBA byte counts, including
values that would wrap on multiplication. With the screen file the
C harness checks 3,280,644 normalized dimension pairs, including values above
65535. The Rust host checks the Profile methods in both orientations.
The MIR mode never falls back to the source parser. It uses the same native
C check, Rust host tests, signature check and demo comparison as the source
experiment. To test the reader locally without downloading an artifact, use
a synthetic fixture. This checks the lowering independently of the compiler.

```sh
(
  set -eu
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  python3 -B rattle/arm64/test_mir.py --fixture "$work/test.rtm"
  ./rattle/check-host.sh --arm64-mir "$work/test.rtm"
)
```

[mir.py](mir.py) implements a subset of the pinned revision’s binary format
in Python. The layout follows `compiler/cli/src/disk.rt`, `encoding/src/file.rt`,
`backend/codegen/src/unit.rt` and the packed types in `mir/src`. It checks
the header shape, checksums, empty versions, default type depth and the known
non-generic signatures with no foreign items. The port module contains
`valid_port(u16) -> bool`. The screen module contains `is_tablet(u32, u32) -> bool`
and `display_density(u32, u32) -> u32`. Both take the shorter side first.
The frame module exposes `frame_pixels(u32, u32) -> u64` and
`frame_fits(u32, u32, u64, u64) -> bool`. The workflow pins the compiler.
The local reader checks the format of the compiler ID only, so use artifacts
from the pinned build.

The reader supports typed constants, local copies, bitwise operations, unsigned
comparisons, nested conditions, blocks, exits and a final return. Each exit
branches to the end of its enclosing block. LLVM phi nodes merge locals
defined on all incoming paths. Unused non-scalar slots are tolerated, but
assignments to them, indirect calls, memory operations and unsupported tags fail
before Clang runs.

Frame dimensions widen to unsigned 64-bit integers before multiplication.
Strict multiplication uses the LLVM unsigned overflow intrinsic and traps on
overflow. Wrapping multiplication uses plain LLVM mul. The reader resolves
the direct call from frame_fits to frame_pixels by item ID, even if the caller
appears first. It rejects unknown targets, recursion and duplicate IDs.

The first [Linux export](https://github.com/ducntvt/android-hub/actions/runs/51018385156)
produced a 290-byte MIR file. Its reserved local types and early exits were
missing from the original synthetic test. The corrected reader was tested
on Apple Silicon with that exact file. All 65,536 inputs matched the C
reference, including 51 accepted ports. The Rust host tests and simulated
demo also passed. The exported bytes are part of the regression test.

## Native device state

The standalone [macOS build](../macos/README.md) also consumes `device.rtm`.
Its two-field Panel struct and two-element u32 array are LLVM values. The
reader promotes the immutable array slot and accepts only constant in-bounds
element references in its lexical scope. State is a fieldless three-way enum
lowered to an internal tag and an exhaustive switch. No aggregate layout
crosses the C ABI. The reader validates the two type declarations, skips
unused generated Drop implementations and rejects calls to them. This subset
does not support arbitrary arrays, owned pointers or payload enums.

## Owned serials

The [records crate](../records/src/lib.rt) accepts a mutable Vec<String> and a
borrowed str. Bazel exports the crate MIR and the actions job checks each of
its four method IDs against the std and alloc MIR from the same compiler.
[records.py](records.py) reads the instantiated types, scoped storage,
borrows, moves and library calls. It accepts only this sequence and the pinned
compiler header. A changed ownership pattern or unsupported method fails
before any LLVM is emitted to stdout.

[Runtime.c](../macos/Runtime.c) provides the allocator and string/vector
operations. A successful push moves the buffer to the list. Allocation or
capacity failure drops the temporary and returns zero to the ADB parser.
This is a private ABI for this path. It does not claim binary compatibility
with the Linux standard library or arbitrary generic code.
