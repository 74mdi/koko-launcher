#!/bin/sh
# Queue runner: wait for the pack lane to finish, then oceanblock solo, then
# the two remaining phase-5 launch tests. One game at a time on the 2GB box.
set -u
cd "$(dirname "$0")/.."
while pgrep -f 'p4launch.sh better-mc-fabric-bmc2-3' >/dev/null 2>&1; do sleep 30; done
echo "p5queue: pack lane done $(date -u +%H:%M:%S)" >> qa/results/batch.log
env QA_DISPLAY=78 QA_SECS=1500 sh qa/p4launch.sh ftb-oceanblock >> qa/results/p4lane-e.log 2>&1
sh qa/p5net.sh >> qa/results/batch.log 2>&1
sh qa/p5spaces.sh >> qa/results/batch.log 2>&1
echo "p5queue: all done $(date -u +%H:%M:%S)" >> qa/results/batch.log
