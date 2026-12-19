#!/usr/bin/env bash
# The only C linkage is to the unmodified 256x256 tick_simd function.
set -euo pipefail
cd "$(dirname "$0")/.."
source "$HOME/.cargo/env"
export RUSTUP_TOOLCHAIN=nightly-2026-08-15
mkdir -p build/references
cd build/references
test -f gol_simd.c || curl -fsSL 'https://gist.githubusercontent.com/CharCoding/52fb584fab2d3632fe2225880890463e/raw/2bd828dd0464744d4a524d219082b74c0bb6b857/gol_simd.c' -o gol_simd.c
echo '56e938db431b1a9405ffc8532e81009d6414b51f9af5840e78bd0728a264daa9  gol_simd.c' | sha256sum -c -
gcc -O3 -march=native -Dmain=upstream_cli -c gol_simd.c -o char.o
src=fast-game-of-life/src/simd.rs
mkdir -p "$(dirname "$src")"
test -f "$src" || curl -fsSL 'https://raw.githubusercontent.com/binary-banter/fast-game-of-life/b7d743e3957c4bbfb1062d9b899bd17454c098fc/src/simd.rs' -o "$src"
echo "2dff900df8be4341e58b0433933339dee5fa253f5f7e1cf22b7343e909deff56  $src" |sha256sum -c -
# Keep the published arithmetic, loads, shifts and stores. Use one thread,
# current nightly API (no LaneCount bounds), and periodic ghosts in the adapter.
python3 - "$src" <<'PY'
from pathlib import Path
import sys
s=Path(sys.argv[1]).read_text()
def between(a,b):return s[s.index(a):s.index(b,s.index(a))]
body=between('    fn sub_step','    pub fn step(')
body+='''    fn serial(field: &[u64], target: &mut [u64], stride: usize, h: usize) {
        let columns = &stride;
        for yl in 0..h {
            let y = yl + 1;
'''
body+=between('                            for x in (1..columns', '                        }\n                    });')
body+='\n        }\n    }\n}\n'
body+=s[s.index('pub fn shl'):].replace('where\n    LaneCount<N>: SupportedLaneCount,\n','')
body=body.replace('rotate_lanes_', 'rotate_elements_')
Path('single.rs').write_text('use std::simd::Simd;\nstruct Packed<const N: usize>;\nimpl<const N: usize> Packed<N> {\n'+body)
src=Path('../../life/bench/src/bench.rs').read_text()
Path('input.rs').write_text(src[src.index('fn random('):src.index('fn direct(')]+src[src.index('fn digest('):src.index('fn run_case(')])
PY
rustc --edition=2024 -C opt-level=3 -C target-cpu=native -C overflow-checks=yes -C panic=abort -C link-arg=char.o ../../references/packed.rs -o ../packed
