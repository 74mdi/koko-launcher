#!/bin/sh
# After p5queue3 (prominence relaunch): retry the two phase-5 launch tests that
# failed on environment (lo down in netns; OOM-adjacent JVM bootstrap).
set -u
cd "$(dirname "$0")/.."
while ! grep -q 'p5queue3: done' qa/results/batch.log 2>/dev/null; do sleep 30; done
echo "p5queue4: phase5 retries $(date -u +%H:%M:%S)" >> qa/results/batch.log
sh qa/p5net.sh >> qa/results/batch.log 2>&1
sh qa/p5spaces.sh >> qa/results/batch.log 2>&1
echo "p5queue4: done $(date -u +%H:%M:%S)" >> qa/results/batch.log
