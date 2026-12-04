#!/bin/sh
# qa/run.sh <mc-version> [loader] [loader-version]
# One headless launch test through the real pipeline (koko-core smoke example):
# install what is missing, launch with a fake offline account under Xvfb with
# software GL, watch for the main-menu marker, confirm the process stays alive
# until the deadline with no crash report and no fatal error, screenshot it.
# Writes qa/results/<id>.log, .png (on marker), and one qa/results/launch.jsonl line.
set -u
cd "$(dirname "$0")/.."

V="$1"; LOADER="${2:-vanilla}"; LVER="${3:-}"
ID="${V}-${LOADER}${LVER:+-$LVER}"
export KOKO_DATA_DIR="${KOKO_DATA_DIR:-/tmp/qa-data}"
export SMOKE_CMD_FILE="qa/results/$ID.cmd"
OUT="qa/results/$ID.log"
SECS="${QA_SECS:-180}"
DISPLAY_NUM=${QA_DISPLAY:-77}

# the lock file outlives a killed Xvfb (process-group cleanup); check liveness
if ! xdpyinfo -display ":$DISPLAY_NUM" >/dev/null 2>&1; then
  rm -f "/tmp/.X${DISPLAY_NUM}-lock"
  setsid nohup Xvfb ":$DISPLAY_NUM" -screen 0 1024x768x24 >/dev/null 2>&1 &
  sleep 2
fi

mkdir -p qa/results
START=$(date +%s)
touch "qa/results/.start-$ID"

# NB: an empty SMOKE_LOADER would select NeoForge in the smoke example.
if [ "$LOADER" = instance ]; then
  # LVER carries the instance name; it keeps its own MC version and loader.
  env LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISPLAY_NUM"     SMOKE_INSTANCE="$LVER" SMOKE_SECS="$SECS"     timeout $((SECS + 120)) ./target/debug/examples/smoke "$V" "$KOKO_DATA_DIR"     >"$OUT" 2>&1 &
elif [ "$LOADER" = vanilla ]; then
  env -u SMOKE_LOADER -u SMOKE_LOADER_VERSION LIBGL_ALWAYS_SOFTWARE=1 \
    DISPLAY=":$DISPLAY_NUM" SMOKE_SECS="$SECS" \
    timeout $((SECS + 120)) ./target/debug/examples/smoke "$V" "$KOKO_DATA_DIR" \
    >"$OUT" 2>&1 &
else
  env LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISPLAY_NUM" \
    SMOKE_LOADER="$LOADER" SMOKE_LOADER_VERSION="$LVER" SMOKE_SECS="$SECS" \
    timeout $((SECS + 120)) ./target/debug/examples/smoke "$V" "$KOKO_DATA_DIR" \
    >"$OUT" 2>&1 &
fi
PID=$!

MARKER_AT=""
while kill -0 $PID 2>/dev/null; do
  if [ -z "$MARKER_AT" ] && grep -qiE 'Created: |Sound engine|atlas' "$OUT" 2>/dev/null; then
    MARKER_AT=$(( $(date +%s) - START ))
    DISPLAY=":$DISPLAY_NUM" scrot -o "qa/results/$ID.png" 2>/dev/null || true
  fi
  # Menu reached: 10s more of stability, then stop the game ourselves. Modern
  # versions need well over 60s to reach the menu under software GL, so the
  # outer cap (SECS, now 180) only bounds how long we wait for the marker.
  if [ -n "$MARKER_AT" ] && [ $(( $(date +%s) - START )) -ge $(( MARKER_AT + 10 )) ]; then
    # timeout puts itself and the managed tree in a process group led by $PID.
    # (dash's kill builtin chokes on the `--` separator - do not re-add it.)
    kill -TERM -"$PID" 2>/dev/null
    echo "run.sh: marker reached, game still alive ${MARKER_AT}s in plus 10s grace, stopping" >> "$OUT"
    break
  fi
  sleep 2
done
wait $PID 2>/dev/null
END=$(date +%s)

STAGE=none
grep -qiE 'Created: |Sound engine|atlas' "$OUT" && STAGE=menu
ALIVE=no
grep -qE "still running after|game still alive" "$OUT" && ALIVE=yes
CRASH=no
# Only this run's instance counts: parallel lanes share the data dir and their
# crash reports would poison this result. The launch command line in the log
# names the instance via -Djava.library.path=.../instances/<name>/.koko/natives.
INST=$(grep -o 'instances/[^/]*/.koko/natives' "$OUT" 2>/dev/null | head -1 | cut -d/ -f2)
if [ -n "$INST" ]; then
  SCAN="$KOKO_DATA_DIR/instances/$INST"
else
  SCAN="$KOKO_DATA_DIR/instances"
fi
if find "$SCAN" -path '*/crash-reports/*.txt' -newer "qa/results/.start-$ID" 2>/dev/null | grep -q .; then
  CRASH=yes
fi
FATAL=no
grep -qiE 'Exception in thread "main"|A fatal error has been detected' "$OUT" && FATAL=yes
# FML 1.4.4-1.5.2 with unreachable relaunch libs stays alive but never starts
# the game: alive must not count as good here.
grep -q "errors during initial FML setup" "$OUT" && FATAL=yes

RESULT=fail
if [ "$STAGE" = menu ] && [ "$ALIVE" = yes ] && [ "$CRASH" = no ] && [ "$FATAL" = no ]; then
  RESULT=pass
elif [ "$CRASH" = yes ]; then RESULT=crash
elif [ "$FATAL" = yes ]; then RESULT=fatal
elif [ "$STAGE" = menu ]; then RESULT="menu-but-not-alive"
elif [ "$ALIVE" = yes ]; then
  # Old versions (<=1.5.2 era) log no menu marker: alive with no crash and no
  # fatal line is its own outcome. Screenshot as visual evidence.
  RESULT="no-marker-alive"
  [ ! -f "qa/results/$ID.png" ] && DISPLAY=":$DISPLAY_NUM" scrot -o "qa/results/$ID.png" 2>/dev/null
fi
NOTE=""
if [ -f "qa/results/$ID.png" ]; then
  SD=$(convert "qa/results/$ID.png" -colorspace Gray -format "%[fx:standard_deviation]" info: 2>/dev/null)
  if [ -n "$SD" ] && [ "$(python3 -c "print(1 if float('$SD') < 0.01 else 0)" 2>/dev/null)" = 1 ]; then
    NOTE="blank-screenshot"
  fi
fi

JAVA=$(sed -n 's/^java: .*(\(.*\))$/\1/p' "$OUT" | head -1)
JAVAP=$(sed -n 's/^java: \([^ ]*\) .*$/\1/p' "$OUT" | head -1)
LOADERV=$(sed -n 's/^loader [a-z]* \(.*\)$/\1/p' "$OUT" | head -1)
CACHE_MB=$(du -sm "$KOKO_DATA_DIR" 2>/dev/null | cut -f1)

python3 - "$ID" "$V" "$LOADER" "$LVER" "$LOADERV" "$RESULT" "$STAGE" "$ALIVE" "$CRASH" "$FATAL" \
  "$JAVA" "$JAVAP" "$MARKER_AT" "$((END-START))" "$CACHE_MB" "$NOTE" <<'PY' >> qa/results/launch.jsonl
import json, sys
(id, v, loader, lver, loaderv, result, stage, alive, crash, fatal,
 java, javap, marker_at, dur, cache, note) = sys.argv[1:17]
print(json.dumps({
  "id": id, "mc": v, "loader": loader,
  "loader_version": loaderv or lver or None,
  "result": result, "stage": stage, "alive": alive, "crash_report": crash,
  "fatal": fatal, "java": java or None, "java_path": javap or None,
  "marker_secs": int(marker_at) if marker_at else None,
  "duration_secs": int(dur), "cache_mb": int(cache),
  "note": note or None,
}))
PY

rm -f "qa/results/.start-$ID"
echo "$ID: $RESULT (stage=$STAGE alive=$ALIVE crash=$CRASH fatal=$FATAL java=$JAVA marker=${MARKER_AT:-none}s)"
