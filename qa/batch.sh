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
    # Pre-1.13 versions never print a menu marker: one alive run is the
    # expected-good outcome, do not burn attempts re-running it.
    OLDEST=$(printf '%s\n1.13\n' "$1" | sort -V | head -1)
    if [ "$OLDEST" = "$1" ] && [ "$1" != "1.13" ]; then
      grep "\"id\": \"$ID\"" qa/results/launch.jsonl | grep -q 'no-marker-alive' && continue
    fi
    ATTEMPTS=$(grep -c "\"id\": \"$ID\"" qa/results/launch.jsonl)
    if [ "$ATTEMPTS" -ge 3 ]; then
      echo "$ID: KNOWN ISSUE after $ATTEMPTS attempts" >> qa/results/batch.log
      continue
    fi
  fi
  # Old-era versions never print a menu marker: cap them lower so they do not
  # burn the full modern-era wait. sort -V orders 1.5.2 < 1.13 < 26.x.
  OLDEST=$(printf '%s\n1.13\n' "$1" | sort -V | head -1)
  if [ "$OLDEST" = "$1" ] && [ "$1" != "1.13" ]; then
    QA_SECS=75 sh qa/run.sh "$@" >> qa/results/batch.log 2>&1
  else
    sh qa/run.sh "$@" >> qa/results/batch.log 2>&1
  fi
done < "$LIST"
echo "BATCH_DONE $LIST" >> qa/results/batch.log
