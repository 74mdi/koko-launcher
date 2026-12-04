#!/bin/sh
# qa/cli.sh: Phase 5 CLI sweep. Every subcommand gets `koko <cmd> --help`
# (must exit 0); read-only commands also run for real against a scratch
# data dir. One jsonl row per check in qa/results/cli.jsonl.
# NB: the CLI has no --json mode at all - recorded as a finding, not faked.
set -u
cd "$(dirname "$0")/.."
K=./target/debug/koko
SCRATCH=/tmp/qa-cli-scratch
OUT=qa/results/cli.jsonl
mkdir -p qa/results
rm -rf "$SCRATCH"; mkdir -p "$SCRATCH"  # deterministic: no leftovers from a previous sweep

row() { # row <check> <result> <note>
  printf '{"id": "cli-%s", "result": "%s", "note": %s}\n' "$1" "$2" "${3:-null}" >> "$OUT"
}

CMDS="credits doctor list versions create login bedrock-import bedrock-games bedrock-use bedrock-remove bedrock-update skin optimize optimize-list bedrock-options jvm-preset java-runtime bedrock-world bedrock-controllers bedrock-pack instance account launch java launch-options update local-server completions logs-share notify-test ping worlds server-list backup-list restore backup-auto backup-prune backup screenshots mods clean activity uri import pack-update pack-rollback setup bedrock-official export crash-report components logs analyze lock sync-options"

for c in $CMDS; do
  if $K "$c" --help >/dev/null 2>&1; then
    row "$c-help" pass
  else
    row "$c-help" fail '"--help exited nonzero"'
  fi
done

# Read-only real runs on the scratch dir (offline-friendly ones only).
run_ro() { # run_ro <name> <args...>
  local n="$1"; shift
  if $K --data-dir "$SCRATCH" "$@" >/dev/null 2>&1; then
    row "$n-run" pass
  else
    row "$n-run" fail "\"exit $? on: $*\""
  fi
}
run_ro credits credits
run_ro list list
run_ro versions versions
run_ro optimize-list optimize-list fabric
run_ro bedrock-games bedrock-games
$K --data-dir "$SCRATCH" create qadummy --mc 1.20.1 >/dev/null 2>&1 && row create-scratch pass || row create-scratch fail '"create exited nonzero"'
run_ro backup-list backup-list qadummy
run_ro account-list account list
run_ro instance-list instance list
run_ro java java
run_ro completions completions bash

# Offline account lifecycle on the scratch dir: create, list, use.
if $K --data-dir "$SCRATCH" account add-offline QaOffline >/dev/null 2>&1; then
  row account-add-offline pass
  $K --data-dir "$SCRATCH" account list 2>/dev/null | grep -qi qaoffline \
    && row account-list-has-offline pass || row account-list-has-offline fail '"new account not listed"'
else
  row account-add-offline fail '"account add exited nonzero"'
fi

echo "CLI_SWEEP_DONE" >> qa/results/batch.log
