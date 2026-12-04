#!/bin/sh
# After the main queue (oceanblock + phase-5 leftovers) finishes, relaunch the
# cleanly re-imported BMC2 instance (the old -3 dir was a partial import).
set -u
cd "$(dirname "$0")/.."
while ! grep -q 'p5queue: all done' qa/results/batch.log 2>/dev/null; do sleep 30; done
echo "p5queue2: bmc2 relaunch $(date -u +%H:%M:%S)" >> qa/results/batch.log
env QA_DISPLAY=78 QA_SECS=900 sh qa/run.sh 1.20.1 instance better-mc-fabric-1-20-1 >> qa/results/batch.log 2>&1
echo "p5queue2: done $(date -u +%H:%M:%S)" >> qa/results/batch.log
