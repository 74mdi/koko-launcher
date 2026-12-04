#!/bin/bash
# waitlog.sh <pattern> <secs>
R=/data/home/mt/out; ID=$(cat $R/current)
for i in $(seq 1 "$2"); do grep -q "$1" "$R/$ID.log" 2>/dev/null && exit 0; sleep 1; done
exit 1
