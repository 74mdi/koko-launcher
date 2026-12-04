#!/bin/sh
# qa/p5c.sh — redo of p5b part1 cases that used wrong create syntax.
set -u
cd "$(dirname "$0")/.."
KOKO="$PWD/target/debug/koko"

row() { python3 -c 'import json,sys,datetime; print(json.dumps({"ts":datetime.datetime.now(datetime.timezone.utc).isoformat(),"id":sys.argv[1],"suite":"phase5","status":sys.argv[2],"alive":sys.argv[3]=="1","crash":False,"fatal":False,"java":"","marker":sys.argv[4],"mem_mb":0,"attempt":1,"log_tail":"","screenshot":""}))' "$1" "$2" "$3" "${4:-}" >> qa/results/launch.jsonl; }

# ---- read-only data folder ----
RO=/tmp/qa-p5ro; rm -rf "$RO"
"$KOKO" --data-dir "$RO" create roinst --mc 1.21.1 > qa/results/p5-readonly-setup.log 2>&1 || { row p5-readonly-dir fail 0 "setup create failed"; }
chmod -R a-w "$RO"
OUT=$("$KOKO" --data-dir "$RO" list 2>&1); RCL=$?
OUT2=$("$KOKO" --data-dir "$RO" create ro2 --mc 1.21.1 2>&1); RCC=$?
{ echo "list rc=$RCL: $OUT"; echo "create rc=$RCC: $OUT2"; } > qa/results/p5-readonly.out
chmod -R u+w "$RO"
if [ $RCL -eq 0 ] && [ $RCC -ne 0 ] && ! echo "$OUT2" | grep -qi panic; then row p5-readonly-dir pass 1 "list ok read-only; create fails cleanly rc=$RCC: $(echo "$OUT2" | head -1)"; else row p5-readonly-dir fail 0 "list rc=$RCL create rc=$RCC: $OUT2"; fi

# ---- full disk (6M tmpfs in user+mount ns) ----
FD=/tmp/qa-p5full; rm -rf "$FD"; mkdir -p "$FD"
OUT=$(unshare -rm sh -c "mount -t tmpfs -o size=6M tmpfs '$FD' && '$KOKO' --data-dir '$FD/d' create full --mc 1.21.1" 2>&1); RC=$?
echo "rc=$RC
$OUT" | tail -6 > qa/results/p5-fulldisk.out
if [ $RC -ne 0 ] && ! echo "$OUT" | grep -qi panic; then row p5-full-disk pass 1 "fails cleanly rc=$RC, no panic: $(echo "$OUT" | tail -1)"; else row p5-full-disk fail 0 "rc=$RC: $OUT"; fi

# ---- interrupted download: kill mid-create, rerun must finish ----
ID=/tmp/qa-p5int; rm -rf "$ID"
setsid "$KOKO" --data-dir "$ID" create int1 --mc 1.19.4 > qa/results/p5-interrupt.first.log 2>&1 &
CPID=$!
sleep 8; kill -KILL -"$CPID" 2>/dev/null || kill -KILL "$CPID" 2>/dev/null
sleep 1
OUT=$("$KOKO" --data-dir "$ID" create int1 --mc 1.19.4 2>&1); RC=$?
echo "$OUT" | tail -3 > qa/results/p5-interrupt.out
if [ $RC -eq 0 ] && [ -d "$ID/instances/int1" ]; then row p5-interrupt-resume pass 1 "killed mid-download, rerun completed"; else row p5-interrupt-resume fail 0 "rc=$RC: $(echo "$OUT" | tail -1)"; fi

# ---- spaces + non-ASCII path ----
SP="/tmp/qa sp ace/hämðï data"; rm -rf "/tmp/qa sp ace"
OUT=$("$KOKO" --data-dir "$SP" create sp1 --mc 1.21.1 2>&1); RC=$?
if [ $RC -eq 0 ] && [ -d "$SP/instances/sp1" ]; then row p5-spaces-path-create pass 1 "created in path with spaces+non-ASCII"; else row p5-spaces-path-create fail 0 "rc=$RC: $(echo "$OUT" | tail -1)"; fi
echo P5C_DONE
