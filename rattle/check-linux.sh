#!/usr/bin/env bash
# Run inside a dedicated Linux environment with an upstream checkout at toolchain/.
set -euo pipefail
cd "$(dirname "$0")"

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

case "${1:-}" in
    ""|--bootstrap) ;;
    *) fail "Usage: ./check-linux.sh [--bootstrap]" ;;
esac
[[ $(uname -s) == Linux && $(uname -m) == x86_64 ]] ||
    fail "Rattle needs x86-64 Linux. Found $(uname -sm)."
grep -qw avx2 /proc/cpuinfo || fail "AVX2 is unavailable in this environment."
for tool in bazel gcc; do
    command -v "$tool" >/dev/null || fail "Missing $tool"
done
[[ -f toolchain/rattle/bootstrap.sh && -d toolchain/antt && -d toolchain/x86-model ]] ||
    fail "Link the upstream repository root at rattle/toolchain."
compiler=toolchain/rattle/build/rattle
if [[ ! -x $compiler && ${1:-} == --bootstrap ]]; then
    command -v rustup >/dev/null || fail "Bootstrapping requires rustup."
    (( BASH_VERSINFO[0] > 4 || (BASH_VERSINFO[0] == 4 && BASH_VERSINFO[1] >= 4) )) ||
        fail "Bootstrapping requires Bash 4.4 or newer."
    (cd -P toolchain/antt && rustup target add x86_64-unknown-linux-musl)
    (cd -P toolchain/rattle && ./bootstrap.sh)
fi
[[ -x $compiler ]] || fail "Compiler missing. Run ./check-linux.sh --bootstrap first."
bazel build //:hub_domain //infrastructure:hub_infrastructure //desktop:hub_desktop //demo:hub_demo
bazel test //records:records_test //:domain_test //infrastructure:infrastructure_test //desktop:desktop_test --test_output=errors
output=$(mktemp)
trap 'rm -f "$output"' EXIT
./bazel-bin/demo/hub_demo | tee "$output"
diff -u demo/expected.txt "$output"
