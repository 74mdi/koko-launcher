#!/bin/sh
# Real end-to-end check against the live Mojang, Fabric and Modrinth services, no account needed.
# Creates an instance, installs a mod with its dependency, exports and re-imports it. usage: test-e2e.sh PATH/TO/koko
set -eu
bin=${1:-target/debug/koko}
d=$(mktemp -d)
k="$bin --data-dir $d"
$k create e2e --mc 1.21.4 --loader fabric
$k mods add e2e iris
$k mods list e2e | grep -q sodium
$k export e2e "$d/e2e.mrpack"
$k import "$d/e2e.mrpack"
[ "$($k list | wc -l)" -eq 2 ]
$k ping mc.hypixel.net >/dev/null
echo "e2e ok"
rm -rf "$d"
