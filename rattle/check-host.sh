#!/bin/bash
# Exercise the Rust-compatible subset without a Linux Rattle compiler.
set -euo pipefail
mir_file=""
screen_file=""
frame_file=""
if [[ ${1:-} == --arm64-mir ]]; then
    [[ ( $# -ge 2 && $# -le 4 ) && -f $2 ]] || { echo 'Expected a .rtm file' >&2; exit 1; }
    mir_file=$2
    if [[ $mir_file != /* ]]; then mir_file="$PWD/$mir_file"; fi
    if [[ $# -ge 3 ]]; then
        [[ -f $3 ]] || { echo 'Expected screen.rtm' >&2; exit 1; }
        screen_file=$3
        if [[ $screen_file != /* ]]; then screen_file="$PWD/$screen_file"; fi
    fi
    if [[ $# == 4 ]]; then
        [[ -f $4 ]] || { echo 'Expected frame.rtm' >&2; exit 1; }
        frame_file=$4
        if [[ $frame_file != /* ]]; then frame_file="$PWD/$frame_file"; fi
    fi
    set -- --arm64-probe
fi
cd "$(dirname "$0")"
case "${1:-}" in
    "") ;;
    --arm64-probe)
        [[ $(uname -sm) == "Darwin arm64" ]] || { echo 'Requires an Apple Silicon Mac' >&2; exit 1; }
        export MACOSX_DEPLOYMENT_TARGET=15.0
        export CARGO_BUILD_TARGET=aarch64-apple-darwin
        python3 -B arm64/test_predicate.py
        python3 -B arm64/test_mir.py
        ;;
    *) echo "Usage: ./check-host.sh [--arm64-probe | --arm64-mir PORT [SCREEN [FRAME]]]" >&2; exit 1 ;;
esac
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/src" "$tmp/demo/src"
stage_sources() {
    for file in "$1"/*.rt; do
        name=$(basename "$file" .rt)
        sed -E '1{/^#!\[dialect\((Rust|Rattle)\)\]$/d;}; /^#\[derive\(Drop\)\]$/d' "$file" > "$2/$name.rs"
    done
}
stage_sources src "$tmp/src"
for package in infrastructure desktop; do
    mkdir -p "$tmp/$package/src"
    stage_sources "$package/src" "$tmp/$package/src"
    cat > "$tmp/$package/Cargo.toml" <<TOML
[package]
name = "hub_$package"
version = "0.0.0"
edition = "2024"

[dependencies]
hub_domain = { package = "hub-host-check", path = ".." }
TOML
done
cp sdk_fixtures.rs ../crates/infrastructure/resources/{sdk-install-plan,android-images}.json "$tmp/infrastructure/src/"
echo '#[cfg(test)] mod sdk_fixtures;' >> "$tmp/infrastructure/src/lib.rs"
printf '\n[dev-dependencies]\nserde_json = "1"\n' >> "$tmp/infrastructure/Cargo.toml"
stage_sources demo/src "$tmp/demo/src"
cat > "$tmp/demo/Cargo.toml" <<'TOML'
[package]
name = "hub_demo"
version = "0.0.0"
edition = "2024"

[dependencies]
hub_domain = { package = "hub-host-check", path = ".." }
hub_desktop = { path = "../desktop" }
hub_infrastructure = { path = "../infrastructure" }
TOML
cp parity.rs "$tmp/src/parity.rs"
echo '#[cfg(test)] mod parity;' >> "$tmp/src/lib.rs"
# Use the workspace lockfile for the reference crate, including serde.
cp ../Cargo.lock "$tmp/"
ln -s "$PWD/../crates/domain" "$tmp/domain"
cat > "$tmp/Cargo.toml" <<'TOML'
[package]
name = "hub-host-check"
version = "0.0.0"
edition = "2024"

[lib]
name = "hub_domain"

[workspace]
members = ["domain", "infrastructure", "desktop", "demo"]

[workspace.package]
version = "0.9.0"
edition = "2024"
publish = false

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }

[dev-dependencies]
android-hub-domain = { path = "domain" }
TOML
if [[ ${1:-} == --arm64-probe ]]; then
    # Replace the Rust copy in the temporary workspace only. A missing native
    # symbol must fail the link instead of silently using the host implementation.
    if [[ -n $mir_file ]]; then
        python3 -B arm64/mir.py "$mir_file" > "$tmp/port.ll"
    else
        python3 arm64/predicate.py src/port.rt > "$tmp/port.ll"
    fi
    xcrun clang -target arm64-apple-macos15 -O2 -c "$tmp/port.ll" -o "$tmp/port.o"
    xcrun clang -target arm64-apple-macos15 -Wall -Wextra -Werror arm64/check_port.c "$tmp/port.o" -o "$tmp/check_port"
    "$tmp/check_port"
    objects=("$tmp/port.o")
    if [[ -n $screen_file ]]; then
        python3 -B arm64/mir.py "$screen_file" > "$tmp/screen.ll"
        xcrun clang -target arm64-apple-macos15 -O2 -c "$tmp/screen.ll" -o "$tmp/screen.o"
        xcrun clang -target arm64-apple-macos15 -Wall -Wextra -Werror arm64/check_screen.c "$tmp/screen.o" -o "$tmp/check_screen"
        "$tmp/check_screen"
        objects+=("$tmp/screen.o")
        cat > "$tmp/src/screen.rs" <<'RS'
unsafe extern "C" {
    fn hub_is_tablet(short: u32, long: u32) -> bool;
    fn hub_display_density(short: u32, long: u32) -> u32;
}
pub fn is_tablet(short: u32, long: u32) -> bool {
    // SAFETY: the checked scalar ABI accepts all pairs of u32 values.
    unsafe { hub_is_tablet(short, long) }
}
pub fn display_density(short: u32, long: u32) -> u32 {
    // SAFETY: the checked scalar ABI accepts all pairs of u32 values.
    unsafe { hub_display_density(short, long) }
}
RS
    fi
    if [[ -n $frame_file ]]; then
        python3 -B arm64/mir.py "$frame_file" > "$tmp/frame.ll"
        xcrun clang -target arm64-apple-macos15 -O2 -c "$tmp/frame.ll" -o "$tmp/frame.o"
        xcrun clang -target arm64-apple-macos15 -Wall -Wextra -Werror arm64/check_frame.c "$tmp/frame.o" -o "$tmp/check_frame"
        "$tmp/check_frame"
        objects+=("$tmp/frame.o")
        cat > "$tmp/src/frame.rs" <<'RS'
unsafe extern "C" {
    fn hub_frame_pixels(width: u32, height: u32) -> u64;
    fn hub_frame_fits(width: u32, height: u32, budget: u64, bytes: u64) -> bool;
}
pub fn frame_pixels(width: u32, height: u32) -> u64 {
    // SAFETY: multiplication of two u32 values fits in u64.
    unsafe { hub_frame_pixels(width, height) }
}
pub fn frame_fits(width: u32, height: u32, budget: u64, bytes: u64) -> bool {
    // SAFETY: the checked ABI accepts integer values and guards byte overflow.
    unsafe { hub_frame_fits(width, height, budget, bytes) }
}
RS
    fi
    xcrun ar rcs "$tmp/libhub_port.a" "${objects[@]}"
    cat > "$tmp/src/port.rs" <<'RS'
#[link(name = "hub_port", kind = "static")]
unsafe extern "C" {
    fn hub_valid_port(port: u16) -> bool;
}
pub fn valid_port(port: u16) -> bool {
    // SAFETY: the generated leaf function accepts all u16 values and returns i1.
    unsafe { hub_valid_port(port) }
}
RS
    cat > "$tmp/build.rs" <<'RS'
fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
}
RS
    xcrun otool -tv "$tmp/port.o"
fi
export CARGO_TARGET_DIR="$tmp/target"
cargo test --manifest-path "$tmp/Cargo.toml" --offline --workspace
cargo run --manifest-path "$tmp/Cargo.toml" --offline -p hub_demo | tee "$tmp/output.txt"
diff -u demo/expected.txt "$tmp/output.txt"
if [[ ${1:-} == --arm64-probe ]]; then
    demo="$tmp/target/aarch64-apple-darwin/debug/hub_demo"
    file "$demo" | grep 'Mach-O 64-bit executable arm64'
    xcrun nm "$demo" | grep ' T _hub_valid_port$'
    codesign --verify --strict "$demo"
fi
