#!/usr/bin/env bash
# Checks that the commits between two revisions follow Conventional Commits, which the release reads to make a version.
# Usage: check-commit-messages.sh <base> <head>
set -euo pipefail
pattern='^(feat|fix|perf|refactor|test|docs|build|ci|chore|style|revert)(\([a-z0-9._/-]+\))?!?: [^ ].*'
failed=0
while IFS= read -r subject; do
  if [[ -n "$subject" && ! "$subject" =~ $pattern ]]; then
    echo "::error::\"$subject\" does not start with a Conventional Commits type (feat:, fix:, docs:, ...)."
    failed=1
  fi
done < <(git log --no-merges --format=%s "$1..$2")
exit "$failed"
