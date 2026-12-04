#!/bin/sh
# Harness self-check: three known-good versions must pass before results count.
set -u
cd "$(dirname "$0")/.."
: > qa/results/selfcheck.status
for v in 1.7.10 1.16.5 1.21.4; do
  echo "start $v $(date +%T)" >> qa/results/selfcheck.status
  QA_SECS=60 sh qa/run.sh "$v" vanilla >> qa/results/selfcheck.status 2>&1
done
echo "SELFCHECK_DONE" >> qa/results/selfcheck.status
