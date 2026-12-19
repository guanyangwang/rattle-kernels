#!/usr/bin/env bash
# Reuse an official bootstrapped checkout when available.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
mkdir -p build results
if [[ -n ${RATTLE_SRC:-} && ! -e upstream-rattle ]]; then
    test -x "$RATTLE_SRC/rattle/build/rattle"
    ln -s "$(realpath "$RATTLE_SRC")" upstream-rattle
fi
if [[ ! -x upstream-rattle/rattle/build/rattle ]] || ! command -v bazel >/dev/null; then
    tools/prerequisites.sh
fi
if [[ ! -x upstream-rattle/rattle/build/rattle ]]; then
    (
      cd upstream-rattle/rattle
      if [[ -d build/stage1/bootstrap.work ]]; then
          echo 'Inspect the interrupted bootstrap in build/stage1/bootstrap.work before restarting.' >&2
          exit 1
      fi
      export JOBS="${JOBS:-6}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
      ./bootstrap.sh
    )
fi
test "$(git -C upstream-rattle rev-parse HEAD)" = "$(cat results/upstream.rev)"
git -C upstream-rattle diff --quiet HEAD
bazel --version
sha256sum -c results/compiler.sha256
