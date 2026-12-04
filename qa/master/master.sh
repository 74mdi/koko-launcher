#!/bin/bash
# master.sh <loader> <mc> [lver] - one master-test version: menu + in-world screenshots.
# Output: /data/home/mt/out/master-<loader>-<mc>-menu.png, -world.png, jsonl row in /data/home/mt/out/master.jsonl
set -u
L="$1"; V="$2"; LVER="${3:-}"
ROOT=/data/home; KD=$ROOT/qa-data; RES=$ROOT/mt/out
mkdir -p "$RES"
ID="master-$L-$V${LVER:+-$LVER}"
export KOKO_DATA_DIR=$KD
DISP=90
if ! xdpyinfo -display ":$DISP" >/dev/null 2>&1; then
  rm -f /tmp/.X${DISP}-lock
  setsid nohup Xvfb ":$DISP" -screen 0 1024x768x24 >/dev/null 2>&1 &
  sleep 2
fi
OUT="$RES/$ID.log"; : > "$OUT"
START=$(date +%s)
if [ "$L" = vanilla ]; then
  env -u SMOKE_LOADER -u SMOKE_LOADER_VERSION LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISP" SMOKE_SECS=1500 \
    setsid timeout 1700 $ROOT/kl-target/debug/examples/smoke "$V" "$KD" >"$OUT" 2>&1 &
else
  env LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISP" SMOKE_LOADER="$L" SMOKE_LOADER_VERSION="$LVER" SMOKE_SECS=1500 \
    setsid timeout 1700 $ROOT/kl-target/debug/examples/smoke "$V" "$KD" >"$OUT" 2>&1 &
fi
PID=$!
OLD=0; case "$V" in a*|b*|infdev*|c*|rd-*) OLD=1;; esac
# menu wait: marker (1.7.10+) or log-quiet fallback
MENU=0
SIZE=0; QUIET=0
for i in $(seq 1 72); do
  kill -0 $PID 2>/dev/null || break
  if grep -qiE 'Created: |Sound engine|atlas' "$OUT" 2>/dev/null; then MENU=1; break; fi
  S=$(stat -c%s "$OUT" 2>/dev/null || echo 0)
  if [ "$S" = "$SIZE" ]; then QUIET=$((QUIET+1)); else QUIET=0; SIZE=$S; fi
  [ $QUIET -ge 4 ] && [ $i -ge 8 ] && MENU=1 && break
  sleep 5
done
[ $MENU = 0 ] && { echo "{\"id\":\"$ID\",\"result\":\"fail\",\"stage\":\"menu-wait\"}" >> "$RES/master.jsonl"; kill -TERM -$PID 2>/dev/null; exit 1; }
sleep 5
cl() {
  # slow click: old LWJGL2 versions poll per-frame and drop instant synthetic clicks
  DISPLAY=":$DISP" xdotool mousemove "$1" "$2" mousedown 1
  sleep 0.4
  DISPLAY=":$DISP" xdotool mouseup 1
}
if [ $OLD = 0 ]; then
  cl 512 590            # first-run accessibility Continue (1.18+), no-op at title
  sleep 3
fi
DISPLAY=":$DISP" scrot -o "$RES/$ID-menu.png"
if [ $OLD = 1 ]; then
  cl 512 377            # Single player
  sleep 4
  cl 512 243            # empty slot 1 (no-op on slotless versions: in-world punch)
  # old versions gen fast but log no marker: fixed wait
  sleep 50
else
  INST=$(ls -td $KD/instances/*/ 2>/dev/null | head -1)
  ATT=0
  while [ $ATT -lt 3 ]; do
    ATT=$((ATT+1))
    cl 512 377            # Singleplayer
    sleep 4
    cl 350 587            # Create (direct flow) or greyed no-op (list flow)
    sleep 3
    cl 663 537            # list: Create New World; ignored if already generating
    sleep 3
    cl 350 587            # Create (list flow's create screen); ignored if already generating
    # verify: world save dir appears OR spawn-gen log marker
    for i in $(seq 1 24); do
      [ -n "$(ls "$INST"minecraft/saves/ 2>/dev/null)" ] && break
      grep -q 'Preparing spawn area' "$OUT" 2>/dev/null && break
      kill -0 $PID 2>/dev/null || break
      sleep 5
    done
    [ -n "$(ls "$INST"minecraft/saves/ 2>/dev/null)" ] && break
    grep -q 'Preparing spawn area' "$OUT" 2>/dev/null && break
    DISPLAY=":$DISP" scrot -o "$RES/$ID-retry$ATT.png"
  done
  # generation wait (modern log markers); cap 8 min
  for i in $(seq 1 96); do
    grep -q 'Time elapsed' "$OUT" 2>/dev/null && break
    [ -n "$(ls "$INST"minecraft/saves/*/stats 2>/dev/null)" ] && [ $OLD = 0 ] && break
    kill -0 $PID 2>/dev/null || break
    sleep 5
  done
fi
# unpause + settle + rotate + world shot
W=$(DISPLAY=":$DISP" xdotool search --name "Minecraft" 2>/dev/null | tail -1)
[ -n "$W" ] && DISPLAY=":$DISP" xdotool windowfocus --sync "$W" 2>/dev/null
cl 512 297              # Back to Game, or harmless crosshair punch
[ $OLD = 1 ] && sleep 10 || sleep 25
DISPLAY=":$DISP" xdotool mousemove_relative -- -450 -70 2>/dev/null
sleep 3
DISPLAY=":$DISP" scrot -o "$RES/$ID-world.png"
kill -TERM -$PID 2>/dev/null; sleep 2; pkill -f 'java.*gameDir' 2>/dev/null
DUR=$(( $(date +%s) - START ))
echo "{\"id\":\"$ID\",\"result\":\"pass\",\"menu_png\":\"$ID-menu.png\",\"world_png\":\"$ID-world.png\",\"secs\":$DUR}" >> "$RES/master.jsonl"
echo "$ID: done ${DUR}s"
