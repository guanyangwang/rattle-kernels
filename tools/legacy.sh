#!/usr/bin/env bash
# Use the Rattle compiler by default. Controls run on exactly the same host.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export BENCH_CPU="${BENCH_CPU:-$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')}"
mode=${1:-verify}
tag="$mode-$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p build results
exec > >(tee "results/$tag.log") 2>&1
echo "CPU $BENCH_CPU, $tag"
if [[ "$mode" == controls ]]; then
    for p in life rsqrt; do tools/compare-rust.sh "$p"; done
    life=build/life-llvm
    rsqrt=build/rsqrt-llvm
elif [[ "$mode" == full || "$mode" == verify ]]; then
    test "$(git -C upstream-rattle rev-parse HEAD)" = "$(cat results/upstream.rev)"
    git -C upstream-rattle diff --quiet HEAD
    test -x upstream-rattle/rattle/build/rattle || { echo 'Run ./prepare.sh first'; exit 1; }
    sha256sum upstream-rattle/rattle/build/rattle
    tools/check-antt.sh life
    tools/check-antt.sh rsqrt
    python3 tools/negative.py
    bazel build //life:life_core //life/bench:life //rsqrt:rsqrt_core //rsqrt/bench:rsqrt
    life=bazel-bin/life/bench/life
    rsqrt=bazel-bin/rsqrt/bench/rsqrt
else
    echo 'usage: ./run.sh [verify|full|controls]' >&2
    exit 2
fi
sha256sum "$life" "$rsqrt"
if [[ "$mode" == verify ]]; then
    "$life"
    "$rsqrt"
    "$life" 20 1024 1024 96 50 1182845
    exit 0
fi
tools/controls.sh
tools/lemire.sh
tools/packed.sh
sha256sum build/rsqrt_avx build/lemire build/packed build/audit
build/search >"results/search-$tag.csv"
python3 tools/life_bench.py "$life" "results/narrow-$tag.csv" --narrow --only 6,12,16,17 --packed --lemire --rounds "${ROUNDS:-13}"
python3 tools/life_bench.py "$life" "results/packed-$tag.csv" --fresh --held-out --only 3,5,6,12,18,19,20 --packed --lemire --rounds "${ROUNDS:-13}"
if [[ ${EARLY:-0} == 1 ]]; then
    python3 tools/life_bench.py "$life" "results/life-$tag.csv" --last 15 --held-out --lemire --rounds "${ROUNDS:-9}"
fi
python3 tools/rsqrt_bench.py "$rsqrt" "$tag" --rounds "${ROUNDS:-9}"
python3 tools/rsqrt_bench.py "$rsqrt" "papers-$tag" --rounds "${ROUNDS:-17}" --only 90,91,92,93,94,96,97,98,100,101,102,103,104,105,106,107,108,109,110
python3 tools/summary.py "$tag" | tee "results/summary-$tag.txt"
