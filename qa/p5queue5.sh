#!/bin/sh
# Last big-pack attempt: memory-tuned (768MB heap) solo retries after the
# phase-5 retries finish. OOM here => KNOWN ISSUE (2GB box).
set -u
cd "$(dirname "$0")/.."
while ! grep -q 'p5queue4: done' qa/results/batch.log 2>/dev/null; do sleep 30; done
echo "p5queue5: tuned big-pack retries $(date -u +%H:%M:%S)" >> qa/results/batch.log
for INST in better-mc-fabric-1-20-1 prominence-ii-hasturian-era; do
  MC=$(grep '^mc_version' "/tmp/qa-data/instances/$INST/instance.cfg" | cut -d'"' -f2)
  echo "p5queue5: $INST $(date -u +%H:%M:%S)" >> qa/results/batch.log
  env QA_DISPLAY=78 QA_SECS=1200 SMOKE_MEM_MB=768 sh qa/run.sh "$MC" instance "$INST" >> qa/results/batch.log 2>&1
done
echo "p5queue5: done $(date -u +%H:%M:%S)" >> qa/results/batch.log
