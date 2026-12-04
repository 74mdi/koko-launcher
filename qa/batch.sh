#!/bin/sh
# qa/batch.sh <id-list-file>: run qa/run.sh for each "mc [loader [lver]]" line
# not already present in launch.jsonl. Safe to restart; resumes by id.
set -u
cd "$(dirname "$0")/.."
LIST="$1"
while IFS= read -r line; do
  [ -z "$line" ] && continue
  set -- $line
  ID="$1-${2:-vanilla}${3:+-$3}"
  # resume = skip passes only; failures retry, but at most 3 attempts (SPEC)
  if [ -f qa/results/launch.jsonl ]; then
    grep "\"id\": \"$ID\"" qa/results/launch.jsonl | grep -q '\"result\": \"pass\"' && continue
    ATTEMPTS=$(grep -c "\"id\": \"$ID\"" qa/results/launch.jsonl)
    if [ "$ATTEMPTS" -ge 3 ]; then
      echo "$ID: KNOWN ISSUE after $ATTEMPTS attempts" >> qa/results/batch.log
      continue
    fi
  fi
  sh qa/run.sh "$@" >> qa/results/batch.log 2>&1
done < "$LIST"
echo "BATCH_DONE $LIST" >> qa/results/batch.log
