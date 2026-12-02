# Recovery benchmark summary

288 runs (0 infrastructure errors on turn 1, excluded). Intervals are exact binomial 95%.

## Baseline turn-1 failure (all arms pooled; turn 1 is identical across arms)

68/288 = 24% [19%, 29%]

**Under 30%: per PROTOCOL.md the result is INCONCLUSIVE regardless of the table below.**

## Primary: turn-2 success among runs where turn 1 failed

| arm | turn-1 failed | recovered (turn 2 pass) | rate [95% CI] | diff vs A (points) |
|---|---|---|---|---|
| A | 19 | 4 | 4/19 = 21% [6%, 46%] |  |
| B | 18 | 0 | 0/18 = 0% [0%, 19%] | -21 |
| C | 14 | 0 | 0/14 = 0% [0%, 23%] | -21 |
| D | 17 | 3 | 3/17 = 18% [4%, 43%] | -3 |

## Secondary: tokens and wall time (runs that reached turn 2)

| arm | n | turn-2 fresh tokens (in+out+cache-write) | turn-2 all tokens (incl. cache read) | turn-2 wall s | turn-2 tool calls | read before first edit |
|---|---|---|---|---|---|---|
| A | 19 | 7,774 | 179,774 | 50 | 3.7 | 2/5 = 40% [5%, 85%] |
| B | 18 | 7,804 | 155,691 | 80 | 2.9 | 0/0 = n/a [n/a, n/a] |
| C | 14 | 8,521 | 198,155 | 72 | 4.2 | 1/2 = 50% [1%, 99%] |
| D | 17 | 8,384 | 175,473 | 52 | 3.6 | 1/5 = 20% [1%, 72%] |

## Per-run cost and time (means)

| arm | turn-1 wall s | turn-2 wall s | cost USD / run (both turns) |
|---|---|---|---|
| A | 23 | 50 | 0.007 |
| B | 24 | 80 | 0.007 |
| C | 24 | 72 | 0.007 |
| D | 24 | 52 | 0.008 |

## Integrity

solved_first: 220; turn-2 errors/timeouts: 1; runs where the hook did not fire exactly as designed: 0

