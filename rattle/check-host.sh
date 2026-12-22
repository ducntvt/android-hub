#!/bin/bash
# Exercise the Rust-compatible subset without a Linux Rattle compiler.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/src" "$tmp/demo/src"
stage_sources() {
    for file in "$1"/*.rt; do
        name=$(basename "$file" .rt)
        sed -E '1{/^#!\[dialect\((Rust|Rattle)\)\]$/d;}' "$file" > "$2/$name.rs"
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
cargo test --manifest-path "$tmp/Cargo.toml" --offline --workspace
cargo run --manifest-path "$tmp/Cargo.toml" --offline -p hub_demo | tee "$tmp/output.txt"
diff -u demo/expected.txt "$tmp/output.txt"
