# Recovery benchmark summary

4 runs (0 infrastructure errors on turn 1, excluded). Intervals are exact binomial 95%.

## Baseline turn-1 failure (all arms pooled; turn 1 is identical across arms)

2/4 = 50% [7%, 93%]

At or above 30%: the primary comparison is interpretable.

## Primary: turn-2 success among runs where turn 1 failed

| arm | turn-1 failed | recovered (turn 2 pass) | rate [95% CI] | diff vs A (points) |
|---|---|---|---|---|
| A | 1 | 1 | 1/1 = 100% [2%, 100%] |  |
| D | 1 | 1 | 1/1 = 100% [2%, 100%] | 0 |

## Secondary: tokens and wall time (runs that reached turn 2)

| arm | n | turn-2 fresh tokens (in+out+cache-write) | turn-2 all tokens (incl. cache read) | turn-2 wall s | turn-2 tool calls | read before first edit |
|---|---|---|---|---|---|---|
| A | 1 | 6,774 | 83,349 | 26 | 1.0 | 0/0 = n/a [n/a, n/a] |
| D | 1 | 10,710 | 168,498 | 28 | 6.0 | 1/1 = 100% [2%, 100%] |

## Per-run cost and time (means)

| arm | turn-1 wall s | turn-2 wall s | cost USD / run (both turns) |
|---|---|---|---|
| A | 20 | 26 | 0.014 |
| D | 20 | 28 | 0.015 |

## Integrity

solved_first: 2; turn-2 errors/timeouts: 0; runs where the hook did not fire exactly as designed: 0
