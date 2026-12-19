#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p build
for f in references/rsqrt_avx.cpp references/audit.cpp references/search.cpp; do
    g++ -O3 -std=c++20 -march=native -ffp-contract=off -fno-fast-math -Wall -Wextra "$f" -o "build/$(basename "$f" .cpp)"
done
