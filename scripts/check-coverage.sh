#!/usr/bin/env bash
# Fails when the tests cover less than 90% of the lines or 80% of the branches. Usage: check-coverage.sh <cobertura file>
set -euo pipefail
rate() { grep -o -m 1 "<coverage[^>]*" "$2" | grep -o "$1=\"[0-9.]*\"" | grep -o '[0-9.]\+'; }
lines="$(rate line-rate "$1")"
branches="$(rate branch-rate "$1")"
awk -v l="$lines" -v b="$branches" 'BEGIN { printf "Lines %.1f%%, branches %.1f%%\n", l * 100, b * 100; exit !(l >= 0.9 && b >= 0.8) }'
