#!/bin/sh
# After p5queue2 (BMC2 relaunch) finishes: relaunch the cleanly re-imported
# Prominence II instance.
set -u
cd "$(dirname "$0")/.."
while ! grep -q 'p5queue2: done' qa/results/batch.log 2>/dev/null; do sleep 30; done
INST=prominence-ii-hasturian-era
if [ ! -f "/tmp/qa-data/instances/$INST/.koko/pack.json" ]; then
  echo "p5queue3: $INST import incomplete, NOT launching" >> qa/results/batch.log
  exit 0
fi
echo "p5queue3: prominence relaunch $(date -u +%H:%M:%S)" >> qa/results/batch.log
env QA_DISPLAY=78 QA_SECS=900 sh qa/run.sh 1.20.1 instance "$INST" >> qa/results/batch.log 2>&1
echo "p5queue3: done $(date -u +%H:%M:%S)" >> qa/results/batch.log
