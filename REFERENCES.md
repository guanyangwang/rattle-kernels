# Measurements and reproduction

We ran both experiments on one logical core of an AMD EPYC Milan virtual machine. Each point uses the median of 21 interleaved rounds after warm-up. The [chart samples](results/trajectory.csv) cover eight Life programs and four reciprocal square root programs. Each speedup divides the first program’s median time by the candidate’s median time in the same experiment.

- **Life** starts with a [cell-by-cell implementation](e2e/large/X00/Extra.rt). Each call evolves the same 1,024 × 1,024 board for 96 generations, starting with about half the cells alive and seed 78113. Packing, updates and unpacking all count. The caller allocates the buffers before timing. The median fell from 753.235 ms to 1.417 ms.
- **Reciprocal square root** starts with [integer binary search](e2e/finite/Common.rt). The [driver](e2e/finite/bench.rs) times batches of 131,072 positive normal binary32 values in mode 1. The median fell from 134.283 to 1.133 ns per input. The [contract](e2e/finite/Spec.antt) also covers positive subnormals and specifies a zero sentinel for all other inputs.

The time axis uses the start of each version’s recorded verification run, relative to the first start in that family. Runs can overlap. Development of the smaller board and the restricted numerical interval preceded these two series. The dots use a later, independent benchmark of the accepted programs. A step up marks the best measured speed among versions submitted up to that point. A later version can be slower.

The [measurement table](results/experiment.csv) includes every verified version. The small-board circuit benchmark repeats three Life programs for comparison. Each row names its group and starting implementation. The [proof records](results/proofs.csv) link the measurements to the programs by SHA-256. Run `python3 tools/trajectory.py` to check the 252 individual samples against these records and regenerate the [SVG](assets/optimization-trajectory.svg). The README uses a double-resolution PNG of that SVG.

## Reproducing the runs

The scripts fetch the [pinned Rattle and AnTT revision](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) and install missing Rust and Bazelisk tools under your user account. The initial build needs network access and substantial disk space. To reuse a bootstrapped checkout, set `RATTLE_SRC` to its repository root before the first run. The script checks the revision and [compiler hashes](results/compiler.sha256).

| Command | What it runs |
| --- | --- |
| `./run.sh` | Check proofs, deliberate errors and independent outputs for 13 representative versions. |
| `./run.sh main` | Also benchmark those 13 versions. |
| `./run.sh chart` | Run the eight large-board versions and four full-domain numerical versions. |
| `./run.sh large` or `./run.sh finite` | Run one panel of the chart. The numerical benchmark also measures three other input distributions. |
| `./run.sh life` or `./run.sh rs` | Run the 15 small-board versions or the 23 scalar and batch versions on [1, 4). |
| `./run.sh search` | Generate 18 circuits and one deliberate error. Check them and time the successful versions alongside two existing programs. |
| `./run.sh all` | Run all 68 verified versions, including the circuit search. |

The driver selects the first available logical CPU and defaults to 21 rounds and a target of 55 ms per sample. Override these with `BENCH_CPU`, `ROUNDS` and `MS`. The finite checks use a prefix of 2²¹ bit patterns by default. Set `SCAN=1` to check all 2³² bit patterns for the selected full-domain and restricted batch implementations. The [original scans](results/universe.csv) include both groups.

New runs write to `build/e2e/`. Inspect `archive/<id>/pass.json`, `negative.diff` and `negative.log` there, along with the raw timing files under `bench/`. The [proof guide](PROOFS.md) explains the scope of each check. Measurement results depend on the machine and the workload.

## Earlier experiments

The earlier code remains available through `./prepare.sh` followed by `./run.sh legacy verify`, `./run.sh legacy full` or `./run.sh legacy controls`. It uses separate benchmarks and has narrower proof coverage. All README comparisons use the verified implementations under `e2e/`.

The earlier Life benchmarks fetch these controls at build time. Original code retains its upstream terms.

- L97 calls [CharCoding's fixed-size AVX2 kernel](https://gist.github.com/CharCoding/52fb584fab2d3632fe2225880890463e) unchanged.
- L98 adapts [Binary Banter](https://github.com/binary-banter/fast-game-of-life/blob/b7d743e3957c4bbfb1062d9b899bd17454c098fc/src/simd.rs) to a serial loop, periodic halos and the pinned Rust SIMD API. The arithmetic and neighbor loads are taken directly from the upstream source. See [the script](tools/packed.sh).
- L99 calls [Lemire's AVX2 byte kernel](https://github.com/lemire/SIMDgameoflife/tree/e8c3450e1e126cfff4a4fdd7486cfc5727cd5dee) with refreshed periodic halos.

The [AVX2 comparison](references/rsqrt_avx.cpp) implements the following numerical methods with explicit arithmetic order. The integer threshold test is independent of the seed.

- [Quake III](https://github.com/id-Software/Quake-III-Arena/blob/master/code/game/q_math.c), the historical initial guess and Newton step.
- [Walczyk, Moroz and Cieśliński](https://arxiv.org/abs/1802.06302), InvSqrt1 and InvSqrt2, methods 100 and 101.
- Carlos F. Borges (2021). [*A Correctly Rounded Newton Step for the Reciprocal Square Root*](https://arxiv.org/abs/2112.14321). arXiv:2112.14321. We implemented Algorithms 2 and 3 in single precision.
