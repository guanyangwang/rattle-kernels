#!/usr/bin/env bash
# Compare LLVM on the same Rust-dialect bodies. The Rattle-specific
# annotations are not Rust syntax. No proof verdict is inferred here.
set -euo pipefail
cd "$(dirname "$0")/.."
source "$HOME/.cargo/env"
export RUSTUP_TOOLCHAIN=nightly-2026-08-15
p=${1:?life or rsqrt}
mkdir -p "build/$p-rust"
cp "$p"/bench/src/bench.rs "build/$p-rust/"
{
    echo '#![feature(portable_simd)]'
    echo "mod bench; fn main() { bench::run(); }"
    sed -E '/^#!\[/d; /^#\[total\]/d; /^    (ensures|requires) /d; /^ghost /d' "$p/src/lib.rt"
} > "build/$p-rust/main.rs"
rustc --edition=2024 -C opt-level=3 -C target-cpu=native -C overflow-checks=yes -C panic=abort "build/$p-rust/main.rs" -o "build/$p-llvm"
