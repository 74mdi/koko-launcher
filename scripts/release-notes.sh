#!/usr/bin/env bash
# Build release notes from conventional commits between two refs.
# Usage: scripts/release-notes.sh [from-ref] [to-ref]
set -euo pipefail

from="${1:-}"
to="${2:-HEAD}"
range="$to"
[ -n "$from" ] && range="$from..$to"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

git log --format='%s%x09%h' "$range" >"$tmp/all" || true

section() {
  local title="$1" file="$2"
  if [ -s "$file" ]; then
    printf '### %s\n\n' "$title"
    sort -u "$file" | while IFS=$'\t' read -r msg hash; do
      printf -- '- %s (%s)\n' "$msg" "$hash"
    done
    printf '\n'
  fi
}

grep -E '^feat(\(|:)' "$tmp/all" | sed -E 's/^feat(\([^)]*\))?!?:[ ]*//' >"$tmp/feat" || true
grep -E '^fix(\(|:)' "$tmp/all" | sed -E 's/^fix(\([^)]*\))?!?:[ ]*//' >"$tmp/fix" || true
grep -E '^perf(\(|:)' "$tmp/all" | sed -E 's/^perf(\([^)]*\))?!?:[ ]*//' >"$tmp/perf" || true
grep -Ev '^(feat|fix|perf|chore|style|ci|test)(\(|:)' "$tmp/all" >"$tmp/other" || true

printf '## what changed\n\n'
section "added" "$tmp/feat"
section "fixed" "$tmp/fix"
section "faster" "$tmp/perf"
section "also" "$tmp/other"

cat <<'TAIL'
---

verify a download against the release checksums:

    sha256sum -c SHA256SUMS

Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher. MIT license. Not affiliated with Mojang or Microsoft.
TAIL
