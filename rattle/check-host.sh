#!/bin/bash
# Exercise the Rust-compatible subset without a Linux Rattle compiler.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/src" "$tmp/tests"
for file in src/*.rt; do
    sed -E '1{/^#!\[dialect\((Rust|Rattle)\)\]$/d;}' "$file" > "$tmp/${file%.rt}.rs"
done
sed '1{/^#!\[dialect(Rust)\]$/d;}' infrastructure/src/lib.rt > "$tmp/tests/infrastructure.rs"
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
android-hub-domain = { path = "domain" }
TOML
cargo test --manifest-path "$tmp/Cargo.toml" --offline --workspace
