#!/bin/sh
# After the tuned big-pack retries: verify the bug-#14 fix with the spaces +
# non-ASCII path launch.
set -u
cd "$(dirname "$0")/.."
while ! grep -q 'p5queue5: done' qa/results/batch.log 2>/dev/null; do sleep 30; done
echo "p5queue6: spaces-path retry $(date -u +%H:%M:%S)" >> qa/results/batch.log
sh qa/p5spaces.sh >> qa/results/batch.log 2>&1
echo "p5queue6: done $(date -u +%H:%M:%S)" >> qa/results/batch.log
