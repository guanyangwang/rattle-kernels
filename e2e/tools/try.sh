#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
id=$1
mode=${2:-build}
mut=${3:-}
: "${E:=$PWD/build/e2e}"
E=$(realpath "$E")
log="$E/attempts/$(date -u +%Y%m%dT%H%M%S%NZ)-$id$mut-$mode"
mkdir -p "$log"
python3 e2e/tools/make.py "$id" "$mut" > "$log/package"
read -r d prog < "$log/package"
cp -r "$d" "$log/source"
ln -sfnT "$log" "$E/attempts/$id$mut"
case "$mode" in
    build) cmd=(bazel build "//$d:${prog}_core" "//$d/run:$prog");;
    dev) cmd=(bazel run "//$d:${prog}_core.dev");;
    *) exit 2;;
esac
{ printf '%q ' "${cmd[@]}"; echo; date -u; } > "$log/command"
status=0
"${cmd[@]}" > "$log/bazel.log" 2>&1 || status=$?
echo "$status" >"$log/status"
date -u >> "$log/command"
echo "$id$mut $mode $log $status"
if (( status )); then
  grep -m18 -E '^error|^    goal|^ERROR|^  ⊢|^ -->' "$log/bazel.log" |cut -c1-200 || true
else
  tail -6 "$log/bazel.log" |cut -c1-200
fi
exit "$status"
