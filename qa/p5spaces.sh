#!/bin/sh
# p5-spaces-path-launch: full install + launch under a data dir with spaces and
# non-ASCII characters ("/tmp/qa sp ace/hämðï data", instance sp1, 1.21.1).
set -u
cd "$(dirname "$0")/.."
ID=p5-spaces-path-launch
export KOKO_DATA_DIR="/tmp/qa sp ace/hämðï data"
export SMOKE_CMD_FILE="qa/results/$ID.cmd"
OUT="qa/results/$ID.log"
SECS=300
DISP=79
if ! xdpyinfo -display ":$DISP" >/dev/null 2>&1; then
  rm -f "/tmp/.X${DISP}-lock"
  setsid nohup Xvfb ":$DISP" -screen 0 1024x768x24 >/dev/null 2>&1 &
  sleep 2
fi
mkdir -p qa/results
touch "qa/results/.start-$ID"
START=$(date +%s)
env LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISP" \
  SMOKE_INSTANCE=sp1 SMOKE_SECS=$SECS \
  timeout $((SECS+180)) ./target/debug/examples/smoke 1.21.1 "$KOKO_DATA_DIR" \
  >"$OUT" 2>&1
END=$(date +%s)

STAGE=none; grep -qiE 'Created: |Sound engine|atlas' "$OUT" && STAGE=menu
ALIVE=no; grep -qE "still running after|game still alive" "$OUT" && ALIVE=yes
CRASH=no
find "$KOKO_DATA_DIR/instances/sp1" -path '*/crash-reports/*.txt' -newer "qa/results/.start-$ID" 2>/dev/null | grep -q . && CRASH=yes
FATAL=no; grep -qiE 'Exception in thread "main"|A fatal error has been detected' "$OUT" && FATAL=yes
STATUS=fail
[ "$STAGE" = menu ] && [ "$ALIVE" = yes ] && [ "$CRASH" = no ] && [ "$FATAL" = no ] && STATUS=pass
[ "$STATUS" = pass ] && DISPLAY=":$DISP" scrot -o "qa/results/$ID.png" 2>/dev/null
rm -f "qa/results/.start-$ID"
python3 - "$ID" "$STATUS" "$ALIVE" "$CRASH" "$FATAL" "$((END-START))" <<'PY' >> qa/results/launch.jsonl
import json, sys, datetime
id, status, alive, crash, fatal, dur = sys.argv[1:7]
print(json.dumps({
  "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(),
  "id": id, "suite": "phase5", "status": status,
  "alive": alive == "yes", "crash": crash == "yes", "fatal": fatal == "yes",
  "java": "", "marker": "1.21.1 vanilla under data dir with spaces+non-ASCII; menu marker + alive judged" if status == "pass" else "see qa/results/p5-spaces-path-launch.log",
  "mem_mb": 0, "attempt": 1, "log_tail": "", "screenshot": "",
  "duration_secs": int(dur),
}))
PY
echo "$ID: $STATUS (stage=$STAGE alive=$ALIVE crash=$CRASH fatal=$FATAL)"
