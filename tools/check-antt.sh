#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
export ANTT_CACHE_DIR="$root/build/standalone-cache"
export PATH="$root/upstream-rattle/rattle/build/cargo/release:$PATH"
p=${1:?life or rsqrt}
cd "proofs/$p"
sha256sum src/Lib.antt
antt check --no-cache src
echo "PASS  $p  $(date -u +%FT%TZ)"
