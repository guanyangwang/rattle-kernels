#!/usr/bin/env bash
# Check the timed functions, their failing mutations and independent outputs first.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
mode=${1:-verify}
case "$mode" in
    legacy) shift; exec tools/legacy.sh "$@" ;;
    full|controls) echo 'Running the earlier benchmarks. Use ./run.sh chart for the README experiments.'
                   exec tools/legacy.sh "$mode" ;;
    verify|main|life|large|rs|finite|search|chart|all) ;;
    *) echo 'usage: ./run.sh [verify|main|life|large|rs|finite|search|chart|all|legacy]' >&2; exit 2 ;;
esac

export E="$PWD/build/e2e"
export BENCH_CPU="${BENCH_CPU:-$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')}"
name="$mode-$(date -u +%Y%m%dT%H%M%S%N)"
timing=(--rounds "${ROUNDS:-21}" --ms "${MS:-55}")
mkdir -p "$E"/{logs,attempts,archive,bench,results,bin}
exec > >(tee "$E/logs/$name.log") 2>&1
echo "Output $E. Timings pinned to logical CPU $BENCH_CPU."
./prepare.sh
for oracle in board audit finite_check; do
    g++ -O3 -std=c++20 -march=native -fno-fast-math -ffp-contract=off "e2e/refs/$oracle.cpp" -o "$E/bin/$oracle"
done

# The default selection includes the first and best versions in both panels.
life=() wide=() rs=() batch=() finite=()
case "$mode" in
    main|verify)
        read -r -a life <variants/life
        read -r -a wide <variants/large
        read -r -a rs <variants/rs
        read -r -a batch <variants/batch
        read -r -a finite <variants/finite
        ;;
    search) life=(L00 L13) ;;
    *)
        case "$mode" in life|all) life=(L0{0..9} L{10..14}) ;; esac
        case "$mode" in large|chart|all) wide=(X00 X0{2..8}) ;; esac
        case "$mode" in rs|all) rs=(S0{0..9} S{10..13}); batch=(B0{0..8}) ;; esac
        case "$mode" in finite|chart|all) finite=(F0{0..3}) ;; esac
        ;;
esac
need=()
if (( ${#life[@]} )); then need+=("${life[@]}"); fi
if (( ${#wide[@]} )); then need+=("${wide[@]}"); fi
if (( ${#rs[@]} )); then need+=("${rs[@]}" "${batch[@]}"); fi
if (( ${#finite[@]} )); then need+=("${finite[@]}"); fi
for v in "${need[@]}"; do
    echo "Verifying $v and checking that the proof rejects a deliberate error."
    if ! python3 e2e/tools/gate.py "$v" >"$E/logs/$name-$v.log" 2>&1; then
        tail -40 "$E/logs/$name-$v.log"
        echo "See $E/attempts/$v/bazel.log and $E/logs/$name-$v.log"
        exit 1
    fi
    tail -1 "$E/logs/$name-$v.log"
done
python3 variants/evidence.py "${need[@]}"
if [[ "$mode" == verify ]]; then exit 0; fi

if [[ "$mode" == search || "$mode" == all ]]; then
    e2e/tools/generate_and_check.sh
    python3 variants/evidence.py C0{1..9} C{10..18}
    python3 e2e/tools/life_time.py "$name-circuits" L00 L13 C0{1..9} C{10..18} --primary "${timing[@]}"
fi
if [[ ${#life[@]} -gt 0 && "$mode" != search ]]; then
    python3 e2e/tools/life_time.py "$name-life" "${life[@]}" --primary "${timing[@]}"
fi
if (( ${#wide[@]} )); then
    python3 e2e/tools/life_time.py "$name-large" "${wide[@]}" --w 1024 --primary "${timing[@]}"
fi
if (( ${#rs[@]} )); then
    if [[ "${SCAN:-0}" == 1 ]]; then
        python3 e2e/tools/universe.py "${batch[@]}" --name "$name-check" --bits 32 --cpu "$BENCH_CPU"
    fi
    python3 e2e/tools/rs_time.py "$name-rs" "${rs[@]}" "${batch[@]}" --n 131072 "${timing[@]}"
fi
if (( ${#finite[@]} )); then
    bits=21
    [[ "${SCAN:-0}" != 1 ]] || bits=32
    python3 e2e/tools/universe.py "${finite[@]}" --name "$name-check" --bits "$bits" --cpu "$BENCH_CPU"
    for m in 1 2 3 4; do
        python3 e2e/tools/rs_time.py "$name-finite$m" "${finite[@]}" --n 131072 "${timing[@]}" --mode "$m"
    done
fi
echo "Timing CSVs are in $E/bench. See archive/<id>/pass.json for proof records."
