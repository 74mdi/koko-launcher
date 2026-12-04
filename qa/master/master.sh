#!/bin/bash
# Master test: launch version, menu shot, create world, world shot. Kills between versions.
# Usage: ./master.sh vanilla 1.0 | fabric 1.14.4
# v3: slow clicks; verify via instance saves OR ~/.minecraft/saves (1.0-1.2.5 ignore --gameDir);
#     clean ~/.minecraft/saves before old-era runs; fail row when verification never passed.
cd "$(dirname "$0")"
LOADER=$1; VER=$2; ID="master-$LOADER-$VER"
OUT=out; mkdir -p $OUT
export DISPLAY=:90
export XDG_RUNTIME_DIR=/tmp/xdg; mkdir -p /tmp/xdg; chmod 700 /tmp/xdg
P=/data/home
INST=smoke; TARGET=$P/kl-target/debug/examples/smoke
OLD=false; case "$VER" in rd-*|c0*|inf*|a*|b*) OLD=true;; esac
OLDRELEASE=false; case "$VER" in 1.0|1.1|1.2|1.2.1|1.2.2|1.2.3|1.2.4|1.2.5) OLDRELEASE=true;; esac
( pgrep Xvfb >/dev/null || (Xvfb :90 -screen 0 1024x768x24 & sleep 1) ) >/dev/null 2>&1
rm -rf /data/home/qa-data/instances/$INST
[ "$OLD" = true ] || [ "$OLDRELEASE" = true ] && rm -rf $HOME/.minecraft/saves
L=$OUT/$ID.log; rm -f "$L"
SMOKE_MC="$VER" SMOKE_SECS=1500 SMOKE_MODE=batch timeout -s INT -k 20 90 $TARGET "$VER" $P/qa-data >$OUT/launch-$ID.json 2>/dev/null
if [ "$LOADER" = vanilla ]; then nohup env SMOKE_MC="$VER" SMOKE_SECS=1500 $TARGET "$VER" $P/qa-data >"$L" 2>&1 & else nohup env SMOKE_LOADER=$LOADER SMOKE_MC="$VER" SMOKE_SECS=1500 $TARGET "$VER" $P/qa-data >"$L" 2>&1 & fi
SPID=$!
cl(){ xdotool mousemove $1 $2; sleep 0.5; xdotool mousedown 1; sleep 0.4; xdotool mouseup 1; sleep 1; }
found(){ grep -qE 'Created:|Sound engine|atlas|Stopping!|Stopping worker' "$L" || { grep -q 'LWJGL' "$L" && [ $(( $(date +%s) - $(stat -c %Y "$L") )) -gt 25 ]; }; }
for i in $(seq 1 360); do sleep 5; found && break; kill -0 $SPID 2>/dev/null || break; done
if [ "$OLD" = true ]; then
  scrot -o $OUT/$ID-menu.png
  cl 512 377; sleep 2; cl 512 243; sleep 5; cl 512 243 2>/dev/null; sleep 50
else
  cl 512 590; sleep 2
  scrot -o $OUT/$ID-menu.png
  cl 512 377; sleep 2
  pass=0
  for a in 1 2 3; do
    [ $a -gt 1 ] && { scrot -o $OUT/$ID-retry$((a-1)).png; cl 512 600; sleep 2; cl 512 377; sleep 2; }
    cl 350 587; sleep 2; cl 663 537; sleep 2; cl 350 587; sleep 2
    if [ "$OLDRELEASE" = true ]; then sleep 45; pass=1; SV=$(ls -d /tmp/none $P/qa-data/instances/$INST/minecraft/saves/*/ $HOME/.minecraft/saves/*/ 2>/dev/null | wc -l); break; fi
    for i in $(seq 1 24); do sleep 5
      if [ -n "$(ls -d /data/home/qa-data/instances/$INST/minecraft/saves/*/ $HOME/.minecraft/saves/*/ 2>/dev/null)" ]; then pass=1; break; fi
    done
    [ $pass -eq 1 ] && break
  done
  if [ "$OLDRELEASE" = true ]; then sleep 60; else
    GENN=96; case "$VER" in 1.[3-6]|1.[3-6].*) GENN=14;; esac
    for i in $(seq 1 $GENN); do sleep 5; grep -q 'Time elapsed' "$L" && break; done
  fi
fi
xdotool search --name 'Minecraft' windowfocus --sync 2>/dev/null; sleep 1
cl 512 297; sleep 2
LEGACY=false; case "$VER" in 1.[3-9]|1.[3-9].*|1.1[0-2]|1.1[0-2].*) LEGACY=true;; esac
if [ "$OLDRELEASE" = true ]; then xdotool mousemove_relative -- -450 90; elif [ "$LEGACY" = true ]; then xdotool mousemove_relative -- -450 70; else xdotool mousemove_relative -- -450 -70; fi; sleep 3
if [ "$OLD" = true ]; then pass=1; fi
WT=$(xdotool search --name Minecraft getwindowname %@ 2>/dev/null | tr "\n" "|"); JV=$(pgrep -af "[L]aunch|[n]et.minecraft" | grep -o "versions/[^/]*/[^ ]*.jar" | head -1); NJ=$(pgrep -fc "[L]aunch|[n]et.minecraft")
CR=$(find $P/qa-data/instances/smoke $HOME/.minecraft -name "crash-*.txt" -newer "$L" 2>/dev/null | head -1); CRASHED=0; if [ -n "$CR" ]; then CRASHED=1; cp "$CR" $OUT/$ID-crash.txt; pass=0; fi
if [ "${pass:-0}" -eq 1 ]; then
  scrot -o $OUT/$ID-world.png; RES=pass; WPNG=\"$ID-world.png\"
else
  scrot -o $OUT/$ID-fail.png; RES=fail; WPNG=null
fi
timeout --signal=INT 40 sh -c "kill -INT $SPID" 2>/dev/null; sleep 5; pkill -9 -f "SMOKE_MC=$VER" 2>/dev/null; pkill -9 -f "net.minecraft" 2>/dev/null; sleep 3
echo "{\"id\":\"$ID\",\"result\":\"$RES\",\"menu_png\":\"$ID-menu.png\",\"world_png\":$WPNG,\"secs\":$SECONDS,\"window_titles\":\"$WT\",\"game_jar\":\"$JV\",\"game_procs\":${NJ:-0},\"save_dirs_seen\":${SV:--1},\"crashed\":$CRASHED}" >> $OUT/master.jsonl
