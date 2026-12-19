# What Rattle verifies

Both benchmarks call the same functions that carry the correctness specifications. Rattle checks termination and the stated output conditions for every input that meets the contract. The benchmark measures speed separately.

## Conway’s Game of Life

The [board specification](e2e/large/Spec.antt) defines one synchronous update by counting eight neighbors. A cell survives with two or three live neighbors. A dead cell becomes alive with three. The edges wrap around in both directions.

The [public function](e2e/large/Header.rt) takes a 1,024 × 1,024 board, preallocated buffers of prescribed lengths and a generation count from 0 to 96. At zero it copies the bytes unchanged. For positive counts, only input byte 1 means alive and each output byte must be 0 or 1. The [fastest implementation](e2e/large/X07/Body.rt) includes packing, [vector updates](e2e/large/X07/Extra.rt), the last odd generation and unpacking. Its [loop invariants](e2e/large/X07/Invariants.antt) and [proof](e2e/large/X07/Proof.antt) connect those operations to the original rules.

The [256 × 256 experiment](e2e/life/Spec.antt) uses the same rules. The [circuit generator](e2e/tools/circuits.py) generates both the row logic and intermediate lemmas. An extra test changes both together. The unchanged rule still rejects the incorrect circuit.

The README animation shows the 97 recorded boards from the [symmetric 256 × 256 example](e2e/life/L13/Body.rt), from generation 0 through 96. Green marks new cells, red marks survivors and paler greens show past activity. The chart uses a separate random 1,024 × 1,024 board.

## Reciprocal square root

For every positive finite binary32 input, including subnormals, the [specification](e2e/finite/Spec.antt) requires the closest representable value to the exact reciprocal square root. It checks the two midpoints between the result and its immediate neighbors using integers. This accounts for unequal spacing around powers of two. The experiment returns positive zero for both zeros, negative values, infinities and NaNs. Floating-point exception flags are outside the contract.

The [fastest implementation](e2e/finite/F03/Extra.rt) widens the input to binary64, takes the square root, divides 1 by it and rounds back to binary32. The [rounding argument](e2e/finite/F03/Extra.antt) and [function proof](e2e/finite/F03/Proof.antt) justify this path. The [batch contract](e2e/finite/BatchHeader.rt) covers every element of any two equal-length slices.

Separate experiments cover [one input](e2e/rs/Header.rt) and [a batch](e2e/batch/BatchHeader.rt) on [1, 4), with zero as the sentinel outside the interval.

## Following a result back to its proof

1. Find the implementation ID in the [measurements](results/experiment.csv). The chart winners are X07 and F03. Find their checksums in the [proof records](results/proofs.csv).
2. Run `python3 e2e/tools/make.py F03` from the repository root. The [generator](e2e/tools/make.py) checks pinned inputs before assembling `src/lib.rt`, `specs/Lib.antt`, `proofs/Lib.antt` and `run/src/bench.rs` under `e2e/gen/F03/`. Substitute X07 for the board example.
3. Run `./run.sh chart`. The [verification script](e2e/tools/gate.py) builds the core and whole program at O3, records the compiler, proof and executable digests, and requires a deliberately incorrect program to fail a functional proof obligation. It also checks the actual outputs independently.
4. Inspect `build/e2e/archive/<id>/pass.json`, `negative.diff` and `negative.log`. The [published digests](variants/reference.json) identify the sources, compiler and binary for each original run. The [Life](e2e/tools/life_time.py) and [numerical](e2e/tools/rs_time.py) timing scripts check the source and executable against the local verification record before benchmarking.

The guarantees depend on [Rattle’s trust model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md), including the toolchain, AnTT and the floating-point model. Input generation, timing, operating system behavior and rendering are outside these algorithm proofs.
