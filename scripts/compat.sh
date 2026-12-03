#!/bin/sh
# Compatibility matrix: starts each Minecraft version through the real launch pipeline with a fake
# account under Xvfb and checks the game gets as far as loading textures. This does NOT join a world.
# usage: scripts/compat.sh 1.7.10 1.12.2 1.16.5 ...   (needs xvfb-run, a Rust toolchain, network)
# Optional: SMOKE_LOADER=fabric|neoforge|forge
set -u
cd "$(dirname "$0")/.."
export KOKO_DATA_DIR="${KOKO_DATA_DIR:-/tmp/koko-compat}"
printf '| version | loader | result |\n| --- | --- | --- |\n'
for v in "$@"; do
  out=$(LIBGL_ALWAYS_SOFTWARE=1 timeout "${COMPAT_TIMEOUT:-90}" xvfb-run -a cargo run -q -p koko-core --example smoke -- "$v" 2>&1 || true)
  if printf '%s' "$out" | grep -qiE 'atlas|Sound engine|Created: '; then r=pass
  elif printf '%s' "$out" | grep -qi 'glfw'; then r='stopped at GLFW (no GPU or display)'
  elif printf '%s' "$out" | grep -q 'still running after'; then r='running, but logs no texture marker (not counted as pass)'
  else r=fail; fi
  printf '| %s | %s | %s |\n' "$v" "${SMOKE_LOADER:-vanilla}" "$r"
done
