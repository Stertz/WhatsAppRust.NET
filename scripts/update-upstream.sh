#!/usr/bin/env bash
# Moves the bridge to another commit of whatsapp-rust: the pin, the lock file, the protobuf and the inventory.
# What is new enters the inventory as pending. It fails when something bridged is gone. Needs Rust.
# Usage: update-upstream.sh <commit> <source of that commit>
set -euo pipefail
source="$(cd "$2" && pwd)"
cd "$(dirname "$0")/.."
[[ "$1" =~ ^[0-9a-f]{40}$ ]] || { echo "Give the whole commit id."; exit 1; }
sed -i "/^whatsapp-rust = /s/rev = \"[0-9a-f]*\"/rev = \"$1\"/" bridge/Cargo.toml
(cd bridge && cargo update --workspace)
bash scripts/sync-proto.sh "$source"
cargo run --quiet --locked --manifest-path tools/upstream-api/Cargo.toml -- update "$source" docs
