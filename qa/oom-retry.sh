#!/bin/sh
# qa/oom-retry.sh [loader-filter]
# Serial 1024MB retry for ids whose LATEST launch.jsonl result is an
# OutOfMemoryError crash at the 512MB sweep cap. The box has 2GB total, so
# this must run as the ONLY active lane (check `pgrep -fc "sh qa/batch.sh"`).
set -u
cd "$(dirname "$0")/.."
FILT="${1:-}"
python3 - "$FILT" <<'PY' > /tmp/oom-ids.txt
import json,sys
filt=sys.argv[1]
rows={}
for l in open('qa/results/launch.jsonl'):
    l=l.strip()
    if not l: continue
    r=json.loads(l); rows[r['id']]=r
for i in sorted(rows):
    r=rows[i]
    if r.get('result') in ('pass','no-marker-alive'): continue
    if filt and r.get('loader')!=filt: continue
    try:
        log=open(f"qa/results/{i}.log",encoding='utf8',errors='replace').read()
    except OSError:
        continue
    # OOM at the sweep cap, or a run killed mid-flight ("exited: None")
    interrupted=log.rstrip().endswith('exited: None')
    if 'OutOfMemoryError' in log or interrupted:
        print(i, r.get('mc',''), r.get('loader','vanilla'), r.get('loader_version',''))
PY
while read -r ID MC LOADER LVER; do
  [ -n "$ID" ] || continue
  [ -f "qa/results/.oom1024-$ID" ] && continue
  touch "qa/results/.oom1024-$ID"
  echo "oom-retry $ID at 1024MB"
  # Never pin the recorded loader version: let smoke resolve the newest
  # stable through the fixed logic, and keep the sweep's test id.
  LVER=""
  if [ "$LOADER" = vanilla ]; then
    SMOKE_MEM_MB=1024 sh qa/run.sh "$MC"
  else
    SMOKE_MEM_MB=1024 sh qa/run.sh "$MC" "$LOADER" "$LVER"
  fi
  # An interrupted run ("exited: None") is not an attempt: allow a re-retry.
  if tail -1 "qa/results/$ID.log" | grep -q "exited: None"; then
    rm -f "qa/results/.oom1024-$ID"
  fi
done < /tmp/oom-ids.txt
echo "oom-retry done"
