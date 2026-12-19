#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=build/references/SIMDgameoflife
rev=e8c3450e1e126cfff4a4fdd7486cfc5727cd5dee
if [[ ! -d $repo/.git ]]; then
  git clone https://github.com/lemire/SIMDgameoflife.git "$repo"
  git -C "$repo" checkout --detach "$rev"
fi
test "$(git -C "$repo" rev-parse HEAD)" = "$rev"
git -C "$repo" diff --exit-code "$rev" -- include/basicautomata.h
g++ -O3 -march=native -std=c++20 -Wall -Wextra -I"$repo/include" references/lemire.cpp -o build/lemire
