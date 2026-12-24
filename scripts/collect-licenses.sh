#!/usr/bin/env bash
# Gathers the licenses of everything linked in the bridge. Usage: collect-licenses.sh <folder>. Needs Rust and jq.
set -euo pipefail
mkdir -p "$1"
out="$(cd "$1" && pwd)"
cd "$(dirname "$0")/../bridge"
printf 'Crates linked in the bridge on at least one platform, with the license each one declares.\n\n' > "$out/CRATES.txt"
missing=0
while IFS=$'\t' read -r name version license manifest; do
  printf '%s %s: %s\n' "$name" "$version" "$license" >> "$out/CRATES.txt"
  folder="$(dirname "$manifest")"
  # A crate of a workspace keeps its license at the root.
  for place in "$folder" "$folder/.." "$folder/../.."; do
    files="$(find "$place" -maxdepth 4 -type f \( -iname 'LICENSE*' -o -iname 'LICENCE*' -o -iname 'COPYING*' -o -iname 'NOTICE*' \) \
      -not -path '*/target/*' -not -name '*.rs' 2>/dev/null | head -20 || true)"
    [[ "$place" == "$folder" || "$manifest" == */git/checkouts/* ]] || files=""
    [[ -z "$files" ]] || break
  done
  if [[ -z "$files" ]]; then
    printf '    (the crate does not carry the text)\n' >> "$out/CRATES.txt"
    missing=$((missing + 1))
    continue
  fi
  mkdir -p "$out/$name-$version"
  while IFS= read -r file; do
    relative="$(realpath --relative-to="$place" "$file")"
    cp "$file" "$out/$name-$version/${relative//\//-}"
  done <<< "$files"
done < <(cargo metadata --locked --format-version 1 | jq -r '
  .resolve.root as $root | .packages[] | select(.id != $root) | [.name, .version, (.license // "see the file"), .manifest_path] | @tsv' | sort)
echo "$(grep -c ': ' "$out/CRATES.txt") crates, $missing without the text of the license."
