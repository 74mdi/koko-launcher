#!/bin/sh
# qa/p5b.sh [part1|part2] — phase 5 CLI edge cases. part1: no game launches.
# part2: launches (offline + spaces path), run only when a lane slot is free.
set -u
cd "$(dirname "$0")/.."
KOKO="$PWD/target/debug/koko"

row() { python3 -c 'import json,sys,datetime; print(json.dumps({"ts":datetime.datetime.now(datetime.timezone.utc).isoformat(),"id":sys.argv[1],"suite":"phase5","status":sys.argv[2],"alive":sys.argv[3]=="1","crash":False,"fatal":False,"java":"","marker":sys.argv[4],"mem_mb":0,"attempt":1,"log_tail":"","screenshot":""}))' "$1" "$2" "$3" "${4:-}" >> qa/results/launch.jsonl; }

PART="${1:-part1}"

if [ "$PART" = part1 ]; then
# ---- fake update server ----
UPD=/tmp/qa-fakeupd
rm -rf "$UPD"; mkdir -p "$UPD/v99.0.0"
printf '#!/bin/sh\necho "koko 99.0.0 (QA fake release)"\n' > "$UPD/koko"
chmod +x "$UPD/koko"
( cd "$UPD" && tar czf "v99.0.0/koko-launcher-99.0.0-linux-x86_64.tar.gz" koko && rm koko )
( cd "$UPD/v99.0.0" && sha256sum koko-launcher-99.0.0-linux-x86_64.tar.gz > SHA256SUMS )
printf '{"tag_name":"v99.0.0","html_url":"http://qa.invalid/v99.0.0"}' > "$UPD/latest.json"
printf '{"tag_name":"v0.0.1","html_url":"http://qa.invalid/v0.0.1"}' > "$UPD/old.json"
( cd "$UPD" && setsid nohup python3 -m http.server 8791 --bind 127.0.0.1 > /dev/null 2>&1 < /dev/null & )
sleep 1

BIN=/tmp/qa-p5/bin; mkdir -p "$BIN"; cp target/debug/koko "$BIN/koko"
export KOKO_UPDATE_API=http://127.0.0.1:8791/latest.json KOKO_UPDATE_BASE=http://127.0.0.1:8791

# 1. update check against fake newer release
OUT=$("$BIN/koko" update 2>&1); echo "$OUT" > qa/results/p5-update-check.out
if echo "$OUT" | grep -q "99.0.0"; then row p5-update-check pass 1 "newer release reported"; else row p5-update-check fail 0 "$OUT"; fi

# 2. apply
OUT=$("$BIN/koko" update --apply 2>&1); echo "$OUT" > qa/results/p5-update-apply.out
V=$("$BIN/koko" --version 2>&1)
if echo "$V" | grep -q "99.0.0"; then row p5-update-apply pass 1 "binary replaced, reports 99.0.0"; else row p5-update-apply fail 0 "apply said: $OUT; version: $V"; fi

# 3. rollback (no built-in downgrade: restore the saved binary, verify)
cp target/debug/koko "$BIN/koko"
V=$("$BIN/koko" --version 2>&1)
if echo "$V" | grep -q "99.0.0"; then row p5-update-rollback fail 0 "restore failed: $V"; else row p5-update-rollback pass 1 "old binary restored, reports $V"; fi

# 4. tamper: wrong sha must refuse and leave the binary untouched
( cd "$UPD/v99.0.0" && sed -i 's/^./0/' SHA256SUMS )
OUT=$("$BIN/koko" update --apply 2>&1); echo "$OUT" > qa/results/p5-update-tamper.out
V=$("$BIN/koko" --version 2>&1)
if echo "$V" | grep -q "99.0.0"; then row p5-update-tamper fail 0 "TAMPERED tarball was installed"; else
  case "$OUT" in *failed*|*mismatch*|*hash*|*Hash*) row p5-update-tamper pass 1 "bad sha refused, binary untouched";; *) row p5-update-tamper fail 0 "unexpected: $OUT";; esac
fi
( cd "$UPD/v99.0.0" && sha256sum koko-launcher-99.0.0-linux-x86_64.tar.gz > SHA256SUMS )

# 5. already-latest / older release
OUT=$(KOKO_UPDATE_API=http://127.0.0.1:8791/old.json "$BIN/koko" update --apply 2>&1)
if echo "$OUT" | grep -qi "already the latest"; then row p5-update-current pass 1 "older release refused"; else row p5-update-current fail 0 "$OUT"; fi

# ---- read-only data folder ----
RO=/tmp/qa-p5ro; rm -rf "$RO"
"$KOKO" --data-dir "$RO" create --name roinst --version 1.21.1 > /dev/null 2>&1
chmod -R a-w "$RO"
OUT=$("$KOKO" --data-dir "$RO" list 2>&1); RCL=$?
OUT2=$("$KOKO" --data-dir "$RO" create --name ro2 --version 1.21.1 2>&1); RCC=$?
echo "list rc=$RCL: $OUT
create rc=$RCC: $OUT2" > qa/results/p5-readonly.out
chmod -R u+w "$RO"
if [ $RCL -eq 0 ] && [ $RCC -ne 0 ] && ! echo "$OUT2" | grep -qi panic; then row p5-readonly-dir pass 1 "list ok read-only; create fails cleanly rc=$RCC"; else row p5-readonly-dir fail 0 "list rc=$RCL create rc=$RCC: $OUT2"; fi

# ---- full disk (6M tmpfs in user+mount ns) ----
FD=/tmp/qa-p5full; rm -rf "$FD"; mkdir -p "$FD"
OUT=$(unshare -rm sh -c "mount -t tmpfs -o size=6M tmpfs '$FD' && '$KOKO' --data-dir '$FD/d' create --name full --version 1.21.1" 2>&1); RC=$?
echo "rc=$RC: $(echo "$OUT" | tail -3)" > qa/results/p5-fulldisk.out
if [ $RC -ne 0 ] && ! echo "$OUT" | grep -qi panic; then row p5-full-disk pass 1 "fails cleanly rc=$RC, no panic"; else row p5-full-disk fail 0 "rc=$RC: $OUT"; fi

# ---- interrupted download: kill mid-create, rerun must finish ----
ID=/tmp/qa-p5int; rm -rf "$ID"
setsid "$KOKO" --data-dir "$ID" create --name int1 --version 1.19.4 > qa/results/p5-interrupt.first.log 2>&1 &
CPID=$!
sleep 8; kill -KILL -"$CPID" 2>/dev/null || kill -KILL "$CPID" 2>/dev/null
sleep 1
OUT=$("$KOKO" --data-dir "$ID" create --name int1 --version 1.19.4 2>&1); RC=$?
echo "$OUT" | tail -3 > qa/results/p5-interrupt.out
if [ $RC -eq 0 ] && [ -d "$ID/instances/int1" ]; then row p5-interrupt-resume pass 1 "killed mid-download, rerun completed"; else row p5-interrupt-resume fail 0 "rc=$RC: $(echo "$OUT" | tail -1)"; fi

# ---- spaces + non-ASCII path (create only; launch in part2) ----
SP="/tmp/qa sp ace/hämðï data"; rm -rf "/tmp/qa sp ace"
OUT=$("$KOKO" --data-dir "$SP" create --name sp1 --version 1.21.1 2>&1); RC=$?
if [ $RC -eq 0 ] && [ -d "$SP/instances/sp1" ]; then row p5-spaces-path-create pass 1 "created in path with spaces+non-ASCII"; else row p5-spaces-path-create fail 0 "rc=$RC: $(echo "$OUT" | tail -1)"; fi
echo P5B_PART1_DONE
else
# ---- part2: launches (need a free game-test slot) ----
# offline launch: smoke (vanilla 1.21.1, fully downloaded) with no network namespace
OUT=$(unshare -rm unshare -n env KOKO_DATA_DIR=/tmp/qa-data QA_SECS=75 QA_DISPLAY=79 sh qa/run.sh 1.21.1 vanilla "" 2>&1)
# run.sh writes its own row 1.21.1-vanilla; add the p5 row from its result
if grep -q "^RESULT pass" qa/results/1.21.1-vanilla.log 2>/dev/null || tail -20 qa/results/launch.jsonl | grep -q '"id":"1.21.1-vanilla".*"status":"pass"'; then row p5-offline-launch pass 1 "menu reached with no network"; else row p5-offline-launch fail 0 "see qa/results/1.21.1-vanilla.log"; fi
# spaces path launch
SP="/tmp/qa sp ace/hämðï data"
OUT=$(KOKO_DATA_DIR="$SP" QA_SECS=90 QA_DISPLAY=79 sh qa/run.sh 1.21.1 vanilla "" 2>&1)
if tail -20 qa/results/launch.jsonl | grep '"id":"1.21.1-vanilla"' | tail -1 | grep -q '"status":"pass"'; then row p5-spaces-path-launch pass 1 "launched from spaces+non-ASCII path"; else row p5-spaces-path-launch fail 0 "see qa/results/1.21.1-vanilla.log"; fi
echo P5B_PART2_DONE
fi
