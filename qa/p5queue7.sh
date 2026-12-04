#!/bin/sh
# p5queue5 ran its tuned retries with the OLD smoke binary (1024MB hardcoded
# for instances - the SMOKE_MEM_MB honor fix landed mid-run). After it drains,
# rerun both big packs at a real 768MB with the new binary, then the spaces
# retry. OOM here is final: KNOWN ISSUE (2GB box).
set -u
cd "$(dirname "$0")/.."
while ! grep -q 'p5queue5: done' qa/results/batch.log 2>/dev/null; do sleep 30; done
echo "p5queue7: real 768MB retries $(date -u +%H:%M:%S)" >> qa/results/batch.log
for INST in better-mc-fabric-1-20-1 prominence-ii-hasturian-era; do
  MC=$(grep '^mc_version' "/tmp/qa-data/instances/$INST/instance.cfg" | cut -d'"' -f2)
  echo "p5queue7: $INST $(date -u +%H:%M:%S)" >> qa/results/batch.log
  env QA_DISPLAY=78 QA_SECS=1200 SMOKE_MEM_MB=768 sh qa/run.sh "$MC" instance "$INST" >> qa/results/batch.log 2>&1
done
echo "p5queue7: spaces retry $(date -u +%H:%M:%S)" >> qa/results/batch.log
sh qa/p5spaces.sh >> qa/results/batch.log 2>&1
echo "p5queue7: done $(date -u +%H:%M:%S)" >> qa/results/batch.log
