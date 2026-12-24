#!/usr/bin/env bash
# Downloads the source of one commit of whatsapp-rust. Usage: fetch-upstream.sh <commit> <folder>
set -euo pipefail
git init --quiet "$2"
git -C "$2" fetch --quiet --depth 1 https://github.com/oxidezap/whatsapp-rust "$1"
git -C "$2" -c advice.detachedHead=false checkout --quiet FETCH_HEAD
