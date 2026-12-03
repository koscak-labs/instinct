# Time to count every surviving rule’s votes

An agent choosing its next experiment needs to know where plausible rules disagree. This benchmark times construction of the exact vote counts for all 65,536 assignments to 16 Boolean checks. Rule filtering, case selection, CLI startup and agent decision time are outside the timed interval.

The fixture constructs real 16-character strings from the input masks and observes whether Rust's unsigned-integer parser accepts each string. Two positions can introduce a letter. Fourteen positions select between digits. Two observed outcomes leave 256 consistent rules. After four more observations, four rules remain. All implementations receive the same surviving rules in the same order.

The direct reference asks every surviving rule for its vote at each input. The original implementation sums integer coefficients and fills the table one cell at a time. An independent blocked implementation precomputes the contribution of the low six inputs and fills contiguous groups of 64 counts. The fourth implementation comes directly from the production Rust export.

## First comparison

On CPU 6 of an Intel Core i9-12900H under shared Linux load, the first production implementation lost to the blocked reference in both fixtures. Median table-construction times used 12 measured rotations following three warm-up rotations.

| Verified labels | Surviving rules | Direct | First production | Independent blocked |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 256 | 48.39 ms | 172.62 µs | 41.39 µs |
| 6 | 4 | 698.51 µs | 141.22 µs | 24.46 µs |

## After introducing blocked evaluation in production

On the same host and pinned core the new production constructor matched every vote of all three references in every rotation. The blocked reference and production use different implementations of the same approach, so their small timing difference should be checked on the deployment hardware.

| Verified labels | Surviving rules | Direct | Original | Independent blocked | Production | Original / production, paired | Independent blocked / production, paired |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 256 | 49.18 ms | 208.29 µs | 36.98 µs | 31.00 µs | 6.56× | 1.09× |
| 6 | 4 | 743.51 µs | 158.31 µs | 26.40 µs | 25.85 µs | 6.10× | 1.03× |

## Reproduce

From the repository root, compile the runner with the same production sources as the checkout. The command below uses the CPU allowed by the operating system. On Linux, replace the last line with `taskset -c 6 target/vote-bench` to reproduce the pinned run, choosing another permitted core if necessary.

```sh
mkdir -p target
rustc --edition 2021 -Awarnings -O bench/case-learning/active-experiment/vote-bench.rs -o target/vote-bench
target/vote-bench
```

The runner rotates all four implementations, discards the first four rotations and records the median of twelve measurements. Each timing includes allocating and filling the output table. The runner compares every integer against the direct reference after each measurement and exits on a mismatch. Timing ratios are medians of paired samples. Recorded measurements used rustc 1.95.0 on x86-64 Linux. The source supports compiling from the checked-in Rust export without Helix or extra crates.
