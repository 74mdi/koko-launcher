#!/bin/sh
# qa/p4launch.sh <instance>... — launch imported pack instances sequentially
# via run.sh instance mode. MC version read from the instance's instance.cfg.
set -u
cd "$(dirname "$0")/.."
DD=/tmp/qa-data
for INST in "$@"; do
  MC=$(grep '^mc_version' "$DD/instances/$INST/instance.cfg" 2>/dev/null | cut -d'"' -f2)
  [ -z "$MC" ] && echo "p4launch: no mc_version for $INST, skipping" >> qa/results/batch.log && continue
  # Never launch a partial import: when the pack record exists, every recorded
  # file must be on disk (BMC2/prominence shipped stale partial instances and
  # then hung on the pack's own missing-mods dialog).
  PJ="$DD/instances/$INST/.koko/pack.json"
  if [ -f "$PJ" ]; then
    MISSING=$(python3 - "$PJ" "$DD/instances/$INST/minecraft" <<'PY'
import json, os, sys
rec, root = sys.argv[1], sys.argv[2]
d = json.load(open(rec))
print(sum(1 for p in d.get('files', {}) if not os.path.exists(os.path.join(root, p))))
PY
)
    if [ "${MISSING:-1}" != "0" ]; then
      echo "p4launch: $INST is a partial import ($MISSING recorded files missing), NOT launching" >> qa/results/batch.log
      continue
    fi
  else
    NMODS=$(ls "$DD/instances/$INST/minecraft/mods" 2>/dev/null | grep -c '\.jar$')
    if [ "${NMODS:-0}" -lt 5 ]; then
      echo "p4launch: $INST has no pack record and only ${NMODS:-0} mod jars - partial import, NOT launching" >> qa/results/batch.log
      continue
    fi
  fi
  echo "p4launch: $INST ($MC)" >> qa/results/batch.log
  QA_SECS=${QA_SECS:-420} sh qa/run.sh "$MC" instance "$INST" >> qa/results/batch.log 2>&1
done
echo "P4LAUNCH_DONE $*" >> qa/results/batch.log
