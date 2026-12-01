# When does proving a room swap pay off?

Eight events fill eight room-and-time slots. Swapping the two identical rooms changes the labels on a timetable while preserving every constraint and the cost. The ordinary solver visited 109,601 states. After Instinct checked the swap, the same solver visited 54,801. An independent enumerator found 40,320 legal labelled timetables and verified that the reduced search kept exactly one of each pair. A direct implementation of the written tactic reached the same answer in the same number of states.

## Three equal-budget searches

Each policy used the same depth-first traversal and got the same node budget per instance. The unaided solver checked every legal branch. The plain-notes comparator implemented the complete written test for whether the rooms were interchangeable. The Instinct policy consulted the native checker once before searching. Both informed policies applied the same first-use rule when their checks allowed it. [Frozen protocol](PROTOCOL.md) · [14 frozen instances](cases.json)

| Outcome across 14 instances | Unaided | Plain notes, implemented directly | Native Instinct check |
|---|---:|---:|---:|
| Instances fully resolved within 64 visited states | 11 | 12 | 12 |
| Feasible instances where an optimum was seen within 64 states | 13/13 | 13/13 | 13/13 |
| Instances fully resolved within 150,000 states | 14 | 14 | 14 |
| States visited to finish all 14 | 111,757 | 55,915 | 55,915 |
| Completed searches matching the independent oracle | 14 | 14 | 14 |

An incumbent found before a search ends is still just the best solution seen so far. At the smaller budget, the two informed policies finished the four-event case in 33 states. The ordinary solver required 65. At the larger budget, the independent oracle examined assignments as permutations of cells and found **41,144 feasible labelled schedules** across the 14 instances. Each completed search matched the required schedule-to-cost map. On reduced cases the oracle checked every swapped schedule and its cost before comparing the exact set of orbit representatives; schedules unchanged by the swap counted once. One instance had no feasible schedules.

## What breaks if the check is skipped?

Instinct authorized 9 candidate swaps and withheld 5. Applying first-use blindly on the five incompatible instances left 22 feasible assignments without either a same-cost representative or their original label. On the calendar case, the blanket rule retained an optimum while losing two valid schedules. Capacity, accessibility and a fixed-room commitment each produced a false report that the instance had no solution. On the cost case, it returned a best cost of 14 where the oracle found 2. A nominal price or room-attribute difference sometimes had no effect because no event could use that placement; both informed policies accepted those safe cases. [Every case and timing sample](results.json)

## The cost of the check

Median total milliseconds per complete search, including one applicability check. Seven interleaved repetitions used the same machine and shuffled arm order on each instance. The direct comparator used the admissible placements already compiled for the shared solver. The native arm launched the CLI and supplied the model as JSON on every timed repetition.

| Events and cells | Unaided states | Reduced states | Unaided, ms | Plain notes, ms | Instinct, ms |
|---:|---:|---:|---:|---:|---:|
| 2 | 5 | 3 | 0.02 | 0.04 | 6.15 |
| 4 | 65 | 33 | 0.15 | 0.11 | 3.97 |
| 6 | 1,957 | 979 | 5.24 | 2.39 | 6.78 |
| 8 | 109,601 | 54,801 | 317.44 | 151.62 | 157.25 |

The median of the fourteen per-case median native check times was 5.81 ms. Eight events were the first sampled size at which the native check repaid its elapsed-time cost against unaided traversal. The largest case accounts for most of the aggregate state reduction. Different hardware, a resident caller, a faster scheduling solver or other constraints can shift the crossover.

This measures a deterministic two-room transposition on a synthetic scheduling model. The observed advantage over unaided search comes from applying a valid reduction. Giving a capable programmer the same written rule produced the same decisions and search counts and lower elapsed times on these scale cases. A different experiment would be needed to measure whether an agent discovers the tactic, chooses to call Instinct, or improves a real schedule.

## Reproduce

From the repository root, build the local executable and run the frozen comparison with Python 3. The runner verifies the fixture, policy and driver digests, rejects an invalid completed search, and records the executable digest, bounded-search results, full-search results, independent oracle counts and raw timing pairs. Timing pairs are `[check_nanoseconds, total_nanoseconds]`. A node is a visited partial or complete assignment, including the empty root. Wall times vary on rerun.

```sh
cargo build --release --locked --offline --bin instinct
python3 -B bench/research/benchmark/run.py target/release/instinct --out /tmp/room-search-results.json
```
