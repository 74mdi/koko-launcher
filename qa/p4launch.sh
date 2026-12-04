#!/bin/sh
# qa/p4launch.sh <instance>... — launch imported pack instances sequentially
# via run.sh instance mode. MC version read from the instance's instance.cfg.
set -u
cd "$(dirname "$0")/.."
DD=/tmp/qa-data
for INST in "$@"; do
  MC=$(grep '^mc_version' "$DD/instances/$INST/instance.cfg" 2>/dev/null | cut -d'"' -f2)
  [ -z "$MC" ] && echo "p4launch: no mc_version for $INST, skipping" >> qa/results/batch.log && continue
  echo "p4launch: $INST ($MC)" >> qa/results/batch.log
  QA_SECS=${QA_SECS:-420} sh qa/run.sh "$MC" instance "$INST" >> qa/results/batch.log 2>&1
done
echo "P4LAUNCH_DONE $*" >> qa/results/batch.log
