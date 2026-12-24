#!/usr/bin/env bash
# Prints the commit of whatsapp-rust the bridge uses.
set -euo pipefail
sed -n 's/^whatsapp-rust = .*rev = "\([0-9a-f]\{40\}\)".*/\1/p' "$(dirname "$0")/../bridge/Cargo.toml" | grep .
