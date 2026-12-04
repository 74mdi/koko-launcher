#!/bin/sh
# qa/p5update.sh — self-update against a fake release feed (phase 5).
# KOKO_UPDATE_BASE is used verbatim (no tag appended), so the fake server
# serves SHA256SUMS and the tarball at its root.
set -u
cd "$(dirname "$0")/.."

row() { python3 -c 'import json,sys,datetime; print(json.dumps({"ts":datetime.datetime.now(datetime.timezone.utc).isoformat(),"id":sys.argv[1],"suite":"phase5","status":sys.argv[2],"alive":sys.argv[3]=="1","crash":False,"fatal":False,"java":"","marker":sys.argv[4],"mem_mb":0,"attempt":1,"log_tail":"","screenshot":""}))' "$1" "$2" "$3" "${4:-}" >> qa/results/launch.jsonl; }

UPD=/tmp/qa-fakeupd
rm -rf "$UPD"; mkdir -p "$UPD"
printf '#!/bin/sh\necho "koko 99.0.0 (QA fake release)"\n' > "$UPD/koko"
chmod +x "$UPD/koko"
( cd "$UPD" && tar czf koko-launcher-99.0.0-linux-x86_64.tar.gz koko && rm koko && sha256sum koko-launcher-99.0.0-linux-x86_64.tar.gz > SHA256SUMS )
printf '{"tag_name":"v99.0.0","html_url":"http://qa.invalid/v99.0.0"}' > "$UPD/latest.json"
printf '{"tag_name":"v0.0.1","html_url":"http://qa.invalid/v0.0.1"}' > "$UPD/old.json"
pkill -f "http.server 8791" 2>/dev/null || true
( cd "$UPD" && setsid nohup python3 -m http.server 8791 --bind 127.0.0.1 > /dev/null 2>&1 < /dev/null & )
sleep 1
curl -sf http://127.0.0.1:8791/SHA256SUMS > /dev/null || { row p5-update-server fail 0 "fake server not serving"; exit 1; }

BIN=/tmp/qa-p5/bin; mkdir -p "$BIN"
reset_bin() { cp target/debug/koko "$BIN/koko"; }
export KOKO_UPDATE_API=http://127.0.0.1:8791/latest.json KOKO_UPDATE_BASE=http://127.0.0.1:8791

reset_bin
OUT=$("$BIN/koko" update 2>&1); echo "$OUT" > qa/results/p5-update-check.out
if echo "$OUT" | grep -q "99.0.0"; then row p5-update-check pass 1 "newer fake release reported"; else row p5-update-check fail 0 "$OUT"; fi

OUT=$("$BIN/koko" update --apply 2>&1); echo "$OUT" > qa/results/p5-update-apply.out
V=$("$BIN/koko" --version 2>&1)
if echo "$V" | grep -q "99.0.0"; then row p5-update-apply pass 1 "binary replaced, reports: $V"; else row p5-update-apply fail 0 "apply: $OUT; version after: $V"; fi

# rollback: no built-in downgrade; restoring the previous binary must work
reset_bin
V=$("$BIN/koko" --version 2>&1)
case "$V" in *99.0.0*) row p5-update-rollback fail 0 "restore failed: $V";; *) row p5-update-rollback pass 1 "previous binary restored, reports: $V";; esac

# tamper: corrupted SHA256SUMS must be refused and leave the binary untouched
( cd "$UPD" && sed -i 's/^./0/' SHA256SUMS )
OUT=$("$BIN/koko" update --apply 2>&1); echo "$OUT" > qa/results/p5-update-tamper.out
V=$("$BIN/koko" --version 2>&1)
if echo "$V" | grep -q "99.0.0"; then row p5-update-tamper fail 0 "TAMPERED tarball installed"; else
  if [ -s "$BIN/koko" ] && "$BIN/koko" --version > /dev/null 2>&1; then row p5-update-tamper pass 1 "hash mismatch refused, original binary intact"; else row p5-update-tamper fail 0 "binary damaged: $OUT"; fi
fi
( cd "$UPD" && sha256sum koko-launcher-99.0.0-linux-x86_64.tar.gz > SHA256SUMS )

OUT=$(KOKO_UPDATE_API=http://127.0.0.1:8791/old.json "$BIN/koko" update --apply 2>&1)
if echo "$OUT" | grep -qi "already the latest"; then row p5-update-current pass 1 "older release not installed"; else row p5-update-current fail 0 "$OUT"; fi
echo P5UPDATE_DONE
