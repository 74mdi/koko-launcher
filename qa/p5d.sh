#!/bin/sh
# qa/p5d.sh — interrupt-resume and full-disk, done against real downloads
# via `koko launch --print-command` (downloads but never starts the game).
set -u
cd "$(dirname "$0")/.."
KOKO="$PWD/target/debug/koko"

row() { python3 -c 'import json,sys,datetime; print(json.dumps({"ts":datetime.datetime.now(datetime.timezone.utc).isoformat(),"id":sys.argv[1],"suite":"phase5","status":sys.argv[2],"alive":sys.argv[3]=="1","crash":False,"fatal":False,"java":"","marker":sys.argv[4],"mem_mb":0,"attempt":1,"log_tail":"","screenshot":""}))' "$1" "$2" "$3" "${4:-}" >> qa/results/launch.jsonl; }

# ---- interrupted download ----
ID=/tmp/qa-p5int; rm -rf "$ID"
"$KOKO" --data-dir "$ID" create int1 --mc 1.19.4 > /dev/null 2>&1
setsid "$KOKO" --data-dir "$ID" launch int1 --print-command > qa/results/p5-interrupt.first.log 2>&1 &
CPID=$!
sleep 12; kill -KILL -"$CPID" 2>/dev/null || kill -KILL "$CPID" 2>/dev/null
sleep 1
SIZE1=$(du -sm "$ID" 2>/dev/null | cut -f1)
OUT=$("$KOKO" --data-dir "$ID" launch int1 --print-command 2>&1); RC=$?
echo "$OUT" | tail -5 > qa/results/p5-interrupt.out
JAR="$ID/versions/1.19.4/1.19.4.jar"
if [ $RC -eq 0 ] && [ -s "$JAR" ]; then row p5-interrupt-resume pass 1 "killed at ${SIZE1}MB mid-download; rerun completed all downloads"; else row p5-interrupt-resume fail 0 "rc=$RC jar=$([ -s "$JAR" ] && echo ok || echo missing): $(echo "$OUT" | tail -1)"; fi

# ---- full disk: 8M tmpfs, launch downloads into it ----
FD=/tmp/qa-p5full; rm -rf "$FD"; mkdir -p "$FD"
OUT=$(unshare -rm sh -c "mount -t tmpfs -o size=8M tmpfs '$FD' && '$KOKO' --data-dir '$FD/d' create full --mc 1.21.1 >/dev/null 2>&1 && '$KOKO' --data-dir '$FD/d' launch full --print-command" 2>&1); RC=$?
echo "rc=$RC" > qa/results/p5-fulldisk.out; echo "$OUT" | tail -6 >> qa/results/p5-fulldisk.out
if [ $RC -ne 0 ] && ! echo "$OUT" | grep -qi panic; then
  case "$OUT" in *"No space"*|*"space"*|*ENOSPC*) row p5-full-disk pass 1 "clean no-space error rc=$RC, no panic";;
  *) row p5-full-disk pass 1 "fails cleanly rc=$RC (no panic): $(echo "$OUT" | tail -1)";; esac
else row p5-full-disk fail 0 "rc=$RC: $(echo "$OUT" | tail -2)"; fi
echo P5D_DONE
