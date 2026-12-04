#!/bin/sh
# qa/pack.sh <list-file>: one pack ref per line (ftb:ID[:VER] or a local
# .mrpack/.zip path). Imports through the real CLI, launches the imported
# instance via qa/run.sh, deletes the instance when the launch passes (SPEC).
set -u
cd "$(dirname "$0")/.."
DD=${KOKO_DATA_DIR:-/tmp/qa-data}
LIST="$1"
mkdir -p qa/results
while IFS= read -r ref; do
  [ -z "$ref" ] && continue
  SID=$(echo "$ref" | tr -c 'a-zA-Z0-9' '-')
  AFILE="qa/results/.attempts-$SID"
  N=$(cat "$AFILE" 2>/dev/null || echo 0)
  [ "$N" -ge 3 ] && echo "pack $ref: KNOWN ISSUE after $N attempts" >> qa/results/batch.log && continue
  # already passed?
  [ -f "qa/results/.pass-$SID" ] && continue
  echo $((N + 1)) > "$AFILE"
  BEFORE=$(mktemp); AFTER=$(mktemp)
  ls "$DD/instances" 2>/dev/null | sort > "$BEFORE"
  echo "pack $ref: importing (attempt $((N + 1)))" >> qa/results/batch.log
  if ! ./target/debug/koko import "$ref" --data-dir "$DD" > "qa/results/pack-$SID-import.log" 2>&1; then
    echo "{\"id\": \"pack-$SID\", \"result\": \"import-fail\", \"stage\": \"import\", \"note\": null}" >> qa/results/launch.jsonl
    rm -f "$BEFORE" "$AFTER"
    continue
  fi
  ls "$DD/instances" | sort > "$AFTER"
  INST=$(comm -13 "$BEFORE" "$AFTER" | head -1)
  rm -f "$BEFORE" "$AFTER"
  if [ -z "$INST" ]; then
    echo "{\"id\": \"pack-$SID\", \"result\": \"import-fail\", \"stage\": \"import\", \"note\": \"no new instance dir\"}" >> qa/results/launch.jsonl
    continue
  fi
  MC=$(python3 -c "import json; print(json.load(open('$DD/instances/$INST/instance.json'))['mc_version'])" 2>/dev/null || echo unknown)
  # big packs need longer to reach the menu under llvmpipe
  QA_SECS=${QA_SECS:-300} sh qa/run.sh "$MC" instance "$INST" >> qa/results/batch.log 2>&1
  # passing test instances get deleted (SPEC); keep failures for the retry.
  # Match this run's own row: the other lane appends to the same file.
  if grep "\"id\": \"$MC-instance-$INST\"" qa/results/launch.jsonl | grep -q '"result": "pass"'; then
    touch "qa/results/.pass-$SID"
    rm -rf "${DD:?}/instances/$INST"
  fi
done < "$LIST"
echo "BATCH_DONE $LIST" >> qa/results/batch.log
