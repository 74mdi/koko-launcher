#!/bin/bash
# batch.sh - run the full master-test sweep, resumable via master.jsonl
cd /data/home/mt
while read -r V; do
  [ -z "$V" ] && continue
  grep -q "\"id\":\"master-vanilla-$V\"" out/master.jsonl 2>/dev/null && continue
  ./master.sh vanilla "$V" >> out/batch.log 2>&1
done < vanilla-list.txt
while read -r V LVER; do
  [ -z "$V" ] && continue
  grep -q "\"id\":\"master-fabric-$V" out/master.jsonl 2>/dev/null && continue
  ./master.sh fabric "$V" $LVER >> out/batch.log 2>&1
done < fabric-list.txt
echo BATCH-DONE >> out/batch.log
