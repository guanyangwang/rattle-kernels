# Two kernels with Rattle

<p align="center">
  <img src="assets/game-of-life.gif" width="256" alt="A symmetric pattern of green and red cells evolving in Conway’s Game of Life">
</p>

We use [Rattle](https://github.com/anthropics/rattle) to run two experiments in verifiable algorithm optimization. Each version in the chart comes with a machine-checked proof that it meets the original specification for its task.

This project was developed by [Guanyang Wang](https://guanyangwang.github.io/) and [Peng Zhang](https://sites.google.com/site/pengzhang27182/).

## Experiments and results

**[Conway’s Game of Life](e2e/large/X07/Body.rt).** We simulated 96 generations on a 1,024 × 1,024 grid in 1.42 ms, including packing and unpacking. That’s **531.6× as fast** as our first implementation, which updated one cell at a time.

**[Reciprocal square root](e2e/finite/F03/Extra.rt).** We proved that our code rounds 1/√*x* correctly for every positive finite 32-bit float. On batches of 131,072 positive normal inputs, it ran **118.6× as fast** as our first implementation, which used integer binary search.

Each red dot shows how fast a verified version ran relative to our starting point. The green line tracks the best speed so far.

[![Speedup over our starting implementations, reaching 531.6× for Game of Life and 118.6× for reciprocal square root](assets/optimization-trajectory.png)](assets/optimization-trajectory.svg)

## Run

Use x86-64 Linux with AVX2 and FMA, Bash, Git, curl, GCC/G++ with C++20 support, Python 3.10 or later, and GNU utilities. The first build can take several hours and needs about 32 GiB of RAM.

```bash
./run.sh              # Verify 13 representative versions
./run.sh chart        # Verify and benchmark all 12 versions in the chart
./run.sh search       # Generate, verify and time 18 Life circuits
SCAN=1 ./run.sh all   # Run all 68 versions and check all 32-bit inputs
```

[Proofs and scope](PROOFS.md) · [Measurements](results/experiment.csv) · [References and reproduction notes](REFERENCES.md)
