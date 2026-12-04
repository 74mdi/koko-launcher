#!/bin/bash
# shot.sh <name>
R=/data/home/mt/out; ID=$(cat $R/current)
DISPLAY=:90 scrot -o "$R/$ID-$1.png" && echo "$R/$ID-$1.png"
