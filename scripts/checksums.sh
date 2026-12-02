#!/bin/sh
# Writes SHA256SUMS for every file in a folder. usage: checksums.sh DIR
set -eu
cd "$1"
rm -f SHA256SUMS
if command -v sha256sum >/dev/null 2>&1; then
  sha256sum -- * > SHA256SUMS
else
  shasum -a 256 -- * > SHA256SUMS
fi
cat SHA256SUMS
