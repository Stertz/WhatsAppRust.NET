#!/usr/bin/env bash
# Writes the notes of a release from its commits. Usage: release-notes.sh <version>
set -euo pipefail
cd "$(dirname "$0")/.."
last="$(git tag --list 'v[0-9]*' --sort=-v:refname | head -1 || true)"
range="${last:+$last..}HEAD"
section() {
  local lines
  lines="$(git log --no-merges --reverse --format='%s (%h)' "$range" | grep -E "$2" | sed -E 's/^[a-z]+(\(([^)]*)\))?!?: /- /' || true)"
  [[ -z "$lines" ]] || printf '## %s\n\n%s\n\n' "$1" "$lines"
}
section 'Breaking changes' '^[a-z]+(\([^)]*\))?!: '
section 'New' '^feat(\([^)]*\))?: '
section 'Fixed' '^(fix|perf)(\([^)]*\))?: '
pinned="$(bash scripts/pinned-upstream.sh)"
cat <<TEXT
## Downloads

- \`WhatsAppRust.NET.$1.nupkg\`: the library, with the bridge of every platform.
- \`whatsapp-bridge-$1-<platform>\`: only the bridge.
- \`SHA256SUMS.txt\`: check the downloads with \`sha256sum -c SHA256SUMS.txt --ignore-missing\`.

Built with whatsapp-rust [\`${pinned:0:8}\`](https://github.com/oxidezap/whatsapp-rust/commit/$pinned).
TEXT
