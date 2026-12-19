#!/usr/bin/env bash
# New x86-64 Linux host, with curl, git, gcc/g++, Python and GNU utilities.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p results build "$HOME/.local/bin"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
rev=$(cat results/upstream.rev)
if [[ ! -d upstream-rattle/.git ]]; then
    git init upstream-rattle
    git -C upstream-rattle remote add origin https://github.com/anthropics/rattle.git
    git -C upstream-rattle fetch --depth 1 origin "$rev"
    git -C upstream-rattle checkout --detach "$rev"
fi
test "$(git -C upstream-rattle rev-parse HEAD)" = "$rev"
git -C upstream-rattle diff --quiet HEAD
if ! command -v rustup >/dev/null; then
    curl --proto '=https' --tlsv1.2 -sSfL https://sh.rustup.rs -o build/rustup-init.sh
    sh build/rustup-init.sh -y --no-modify-path --default-toolchain none
fi
(cd upstream-rattle/antt && rustup toolchain install nightly-2026-08-15 --profile minimal --component clippy,rustfmt --target x86_64-unknown-linux-musl)
if ! command -v bazel >/dev/null; then
    curl -fsSL https://github.com/bazelbuild/bazelisk/releases/download/v1.31.0/bazelisk-linux-amd64 -o build/bazelisk
    echo '37c6c243a5a0d2cb6a16a74012c108c47ae9eb5c0455251881e66e7f393a4ce1  build/bazelisk' | sha256sum -c -
    install -m 755 build/bazelisk "$HOME/.local/bin/bazel"
fi
bazel --version
