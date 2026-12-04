#!/bin/sh
# qa/mods.sh <loader> <mc1,mc2,mc3> <slug-list-file>: Phase 3. For each MC
# version: create an instance, then per mod: install (with deps) + launch.
# One jsonl row per mod install and per launch.
set -u
cd "$(dirname "$0")/.."
DD=${KOKO_DATA_DIR:-/tmp/qa-data}
LOADER="$1"; MCS="$2"; SLUGS="$3"
K=./target/debug/koko
row() { python3 -c "import json,sys; print(json.dumps({'id': sys.argv[1], 'mc': sys.argv[2], 'loader': sys.argv[3], 'result': sys.argv[4], 'stage': 'phase3', 'note': sys.argv[5] if len(sys.argv)>5 else None}))" "$1" "$2" "$3" "$4" "${5:-}" >> qa/results/launch.jsonl; }
for MC in $(echo "$MCS" | tr ',' ' '); do
  INST="p3-$LOADER-$(echo "$MC" | tr . -)"
  rm -rf "$DD/instances/$INST"
  if ! $K create "$INST" --mc "$MC" --loader "$LOADER" --data-dir "$DD" > "qa/results/p3-create-$INST.log" 2>&1; then
    row "p3-$LOADER-$MC-create" "$MC" "$LOADER" fail "$(tail -1 qa/results/p3-create-$INST.log | head -c 100)"
    continue
  fi
  while IFS= read -r slug; do
    [ -z "$slug" ] && continue
    AFILE="qa/results/.p3attempts-$INST-$slug"
    N=$(cat "$AFILE" 2>/dev/null || echo 0); [ "$N" -ge 3 ] && continue
    if grep -q "\"id\": \"p3-$MC-$LOADER-$slug-launch\"" qa/results/launch.jsonl 2>/dev/null && grep "\"id\": \"p3-$MC-$LOADER-$slug-launch\"" qa/results/launch.jsonl | grep -q pass; then continue; fi
    if $K mods add "$INST" "$slug" --data-dir "$DD" > "qa/results/p3-add-$INST-$slug.log" 2>&1; then
      row "p3-$MC-$LOADER-$slug-install" "$MC" "$LOADER" pass
    else
      if grep -q "no $LOADER build of" "qa/results/p3-add-$INST-$slug.log"; then
        row "p3-$MC-$LOADER-$slug-install" "$MC" "$LOADER" skip "no $LOADER build for $MC exists upstream"
      else
        row "p3-$MC-$LOADER-$slug-install" "$MC" "$LOADER" fail "$(tail -1 qa/results/p3-add-$INST-$slug.log | head -c 100)"
      fi
      continue
    fi
    # launch just this mod: fresh instance dir would be slow; launch the
    # accumulating instance and name the row after the mod just added.
    QA_SECS=${QA_SECS:-420} sh qa/run.sh "$MC" instance "$INST" >> qa/results/batch.log 2>&1
    cp "qa/results/$MC-instance-$INST.log" "qa/results/p3-launch-$INST-$slug.log" 2>/dev/null || true
    cp "qa/results/$MC-instance-$INST.cmd" "qa/results/p3-launch-$INST-$slug.cmd" 2>/dev/null || true
    LAST=$(grep "\"id\": \"$MC-instance-$INST\"" qa/results/launch.jsonl | tail -1)
    RES=$(echo "$LAST" | python3 -c "import json,sys; print(json.loads(sys.stdin.read())['result'])" 2>/dev/null || echo fail)
    # rename the generic row to the mod-scoped id by appending ours too
    row "p3-$MC-$LOADER-$slug-launch" "$MC" "$LOADER" "$RES"
    echo $((N + 1)) > "$AFILE"
  done < "$SLUGS"
  rm -rf "$DD/instances/$INST"
done
echo "MODS_DONE $LOADER" >> qa/results/batch.log
