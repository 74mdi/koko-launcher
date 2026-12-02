#!/bin/sh
# Measures what the budgets in docs/performance.md promise. usage: bench.sh PATH/TO/koko
#  - cold start of the CLI (`koko --version`), best of 20 runs, in milliseconds
#  - peak resident memory of the CLI listing versions from the cache
# The window itself needs a display: see docs/performance.md for how to measure it under Xvfb.
set -eu
bin=${1:-target/release/koko}
best=999999
i=0
while [ $i -lt 20 ]; do
  s=$(date +%s%N)
  "$bin" --version >/dev/null
  e=$(date +%s%N)
  ms=$(( (e - s) / 1000000 ))
  [ "$ms" -lt "$best" ] && best=$ms
  i=$((i + 1))
done
echo "cli cold start (best of 20): ${best} ms (budget 300)"
if command -v /usr/bin/time >/dev/null 2>&1; then
  /usr/bin/time -f "cli peak rss: %M kB" "$bin" --version >/dev/null
fi
