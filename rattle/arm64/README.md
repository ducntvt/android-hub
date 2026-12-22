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

## Next experiment with actual compiler output

[export-mir.sh](export-mir.sh) follows the interface and MIR commands in
`tests/config/effort.sh`. It needs the pinned, bootstrapped x86-64 Linux
compiler under `rattle/toolchain`. Only its shell syntax has been checked on Mac.
From that Linux checkout, use a fresh output location.

```sh
./rattle/arm64/export-mir.sh > /tmp/hub-port.rtm
```

The per-crate `mir` output is a versioned binary, distinct from whole-program
`verdict --mir` and LLVM IR. Use the matching compiler's
`cli::disk::read_with_limits` with `Kind::Mir` and `(Unit, Foreign)`, as in
`compiler/cli/rattle/src/interpret.rt`. Export only the typed function, locals,
operands and control flow required by this predicate. Reject mismatched headers,
foreign items and unknown statements. Replace the experimental source parser
with that input and repeat the exhaustive test before adding more functions.
Keep the compiler on Linux until the generated code and runtime work on Darwin.
