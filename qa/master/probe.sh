#!/bin/bash
# probe.sh <loader> <mc> [lver] - launch via koko smoke, wait for menu, screenshot; leave game running
set -u
L="$1"; V="$2"; LVER="${3:-}"
ROOT=/data/home; KD=$ROOT/qa-data; RES=$ROOT/mt/out
mkdir -p "$RES"
ID="$L-$V${LVER:+-$LVER}"
export KOKO_DATA_DIR=$KD
DISP=90
if ! xdpyinfo -display ":$DISP" >/dev/null 2>&1; then
  rm -f /tmp/.X${DISP}-lock
  setsid nohup Xvfb ":$DISP" -screen 0 1024x768x24 >/dev/null 2>&1 &
  sleep 2
fi
OUT="$RES/$ID.log"; : > "$OUT"
if [ "$L" = vanilla ]; then
  env -u SMOKE_LOADER -u SMOKE_LOADER_VERSION LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISP" SMOKE_SECS=1200 \
    setsid timeout 1500 $ROOT/kl-target/debug/examples/smoke "$V" "$KD" >"$OUT" 2>&1 &
else
  env LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":$DISP" SMOKE_LOADER="$L" SMOKE_LOADER_VERSION="$LVER" SMOKE_SECS=1200 \
    setsid timeout 1500 $ROOT/kl-target/debug/examples/smoke "$V" "$KD" >"$OUT" 2>&1 &
fi
echo $! > "$RES/$ID.pid"
echo "$ID" > "$RES/current"
# menu wait: modern marker, or old-era log-quiet
for i in $(seq 1 100); do
  kill -0 "$(cat $RES/$ID.pid)" 2>/dev/null || { echo "probe: process died"; exit 1; }
  if grep -qiE 'Created: |Sound engine|atlas' "$OUT" 2>/dev/null; then break; fi
  sleep 5
done
sleep 8
DISPLAY=":$DISP" scrot -o "$RES/$ID-menu.png"
echo "probe: menu shot $RES/$ID-menu.png"
