#!/bin/bash
# Exercise the Rust-compatible subset without a Linux Rattle compiler.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/src" "$tmp/tests/infrastructure"
stage_sources() {
    for file in "$1"/*.rt; do
        name=$(basename "$file" .rt)
        sed -E '1{/^#!\[dialect\((Rust|Rattle)\)\]$/d;}' "$file" > "$2/$name.rs"
    done
}
stage_sources src "$tmp/src"
stage_sources infrastructure/src "$tmp/tests/infrastructure"
mv "$tmp/tests/infrastructure/lib.rs" "$tmp/tests/infrastructure/main.rs"
cp sdk_fixtures.rs ../crates/infrastructure/resources/{sdk-install-plan,android-images}.json "$tmp/tests/infrastructure/"
echo 'mod sdk_fixtures;' >> "$tmp/tests/infrastructure/main.rs"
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
members = ["domain"]

[workspace.package]
version = "0.9.0"
edition = "2024"
publish = false

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }

[dev-dependencies]
serde_json = "1"
android-hub-domain = { path = "domain" }
TOML
cargo test --manifest-path "$tmp/Cargo.toml" --offline --workspace
