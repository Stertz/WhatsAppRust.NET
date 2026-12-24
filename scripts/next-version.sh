#!/usr/bin/env bash
# Prints the version the commits since the last release ask for, or nothing when none of them does.
# feat raises the minor, fix and perf the patch, and a breaking change ("!") the major; before 1.0 it raises the minor.
set -euo pipefail
last="$(git tag --list 'v[0-9]*' --sort=-v:refname | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | head -1 || true)"
[[ -n "$last" ]] || { echo 0.1.0; exit; }
subjects="$(git log --no-merges --format=%s "$last..HEAD")"
IFS=. read -r major minor patch <<< "${last#v}"
if grep -qE '^[a-z]+(\([^)]*\))?!: ' <<< "$subjects"; then
  if [[ "$major" == 0 ]]; then echo "0.$((minor + 1)).0"; else echo "$((major + 1)).0.0"; fi
elif grep -qE '^feat(\([^)]*\))?: ' <<< "$subjects"; then
  echo "$major.$((minor + 1)).0"
elif grep -qE '^(fix|perf)(\([^)]*\))?: ' <<< "$subjects"; then
  echo "$major.$minor.$((patch + 1))"
fi
