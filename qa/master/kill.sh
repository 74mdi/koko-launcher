#!/bin/bash
R=/data/home/mt/out; ID=$(cat $R/current 2>/dev/null)
[ -n "$ID" ] && kill -TERM -"$(cat $R/$ID.pid)" 2>/dev/null
sleep 2; pkill -f 'java.*gameDir' 2>/dev/null; true
