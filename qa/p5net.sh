#!/bin/sh
# p5-no-network-launch: a fully installed instance must still launch with the
# network namespace removed (offline account, all files cached).
set -u
cd "$(dirname "$0")/.."
ID=p5-no-network-launch
export KOKO_DATA_DIR=/tmp/qa-data
export SMOKE_CMD_FILE="qa/results/$ID.cmd"
OUT="qa/results/$ID.log"
SECS=120
DISP=79
if ! xdpyinfo -display ":$DISP" >/dev/null 2>&1; then
  rm -f "/tmp/.X${DISP}-lock"
  setsid nohup Xvfb ":$DISP" -screen 0 1024x768x24 >/dev/null 2>&1 &
  sleep 2
fi
mkdir -p qa/results
touch "qa/results/.start-$ID"
START=$(date +%s)
# plain `unshare -n` is denied in this sandbox; -rm wrapper works. lo must be
# brought up inside the namespace: with lo down, the game's own log4j NPEs in
# NetUtils.getLocalHostname before the window opens (JVM behavior, not koko).
unshare -rm unshare -n sh -c '
  ip link set lo up
  exec env LIBGL_ALWAYS_SOFTWARE=1 DISPLAY='":$DISP"' \
    SMOKE_INSTANCE=smoke SMOKE_SECS='"$SECS"' \
    timeout '"$((SECS+120))"' ./target/debug/examples/smoke 1.7.10 '"$KOKO_DATA_DIR"'
' >"$OUT" 2>&1
END=$(date +%s)

ALIVE=no; grep -qE "still running after|game still alive" "$OUT" && ALIVE=yes
BOOT=no; grep -qiE 'LWJGL|SoundSystem|Created: |Sound engine' "$OUT" && BOOT=yes
CRASH=no
find "$KOKO_DATA_DIR/instances/smoke" -path '*/crash-reports/*.txt' -newer "qa/results/.start-$ID" 2>/dev/null | grep -q . && CRASH=yes
FATAL=no; grep -qiE 'Exception in thread "main"|A fatal error has been detected|errors during initial FML setup' "$OUT" && FATAL=yes
NETERR=$(grep -ciE 'UnknownHostException|ConnectException|Network is unreachable' "$OUT" || true)
STATUS=fail
[ "$ALIVE" = yes ] && [ "$BOOT" = yes ] && [ "$CRASH" = no ] && [ "$FATAL" = no ] && STATUS=pass
rm -f "qa/results/.start-$ID"
python3 - "$ID" "$STATUS" "$ALIVE" "$CRASH" "$FATAL" "$NETERR" "$((END-START))" <<'PY' >> qa/results/launch.jsonl
import json, sys, datetime
id, status, alive, crash, fatal, neterr, dur = sys.argv[1:8]
print(json.dumps({
  "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(),
  "id": id, "suite": "phase5", "status": status,
  "alive": alive == "yes", "crash": crash == "yes", "fatal": fatal == "yes",
  "java": "", "marker": "1.7.10 smoke instance, network namespace removed (unshare -n, lo up, no external connectivity); boot+log-alive judged, net-errors-in-log=%s" % neterr,
  "mem_mb": 0, "attempt": 1, "log_tail": "", "screenshot": "",
  "duration_secs": int(dur),
}))
PY
echo "$ID: $STATUS (alive=$ALIVE boot=$BOOT crash=$CRASH fatal=$FATAL neterr=$NETERR)"
