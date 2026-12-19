#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${E:=$PWD/build/e2e}"
python3 e2e/tools/circuits.py --emit |tee "$E/logs/circuits.log"
if e2e/tools/try.sh C00 build >"$E/logs/circuits-negative.log" 2>&1; then
    echo 'Rejected circuit was accepted'
    exit 2
fi
grep -q 'reuse-check0' "$E/attempts/C00/bazel.log"
grep -q 'Path Bool false true' "$E/attempts/C00/bazel.log"
grep '^error:' "$E/attempts/C00/bazel.log" |cut -c1-156
for v in C0{1..9} C{10..18};do
    date -u
    python3 e2e/tools/gate.py "$v" >"$E/logs/gate-$v.log" 2>&1 || {
        tail -15 "$E/logs/gate-$v.log"
        exit 3
    }
    tail -1 "$E/logs/gate-$v.log"|cut -c1-84
done
