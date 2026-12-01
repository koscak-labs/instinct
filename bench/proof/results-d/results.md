| Arm | Positive accuracy (runs) | 95% CI | Tasks right by majority (of 30) | Wrong-application rate on negatives | 95% CI | Mean input tokens per task | Mean output tokens per run | Mean cost per run |
| --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: |
| A empty | 49/90 = 54.4% | 44.2% to 64.3% | 16 | 0/30 = 0.0% | 0.0% to 11.4% | 18,926 | 313 | $0.0017 |
| B CLAUDE.md | 74/90 = 82.2% | 73.1% to 88.8% | 24 | 0/30 = 0.0% | 0.0% to 11.4% | 26,840 | 327 | $0.0032 |
| C Instinct (run 1) | 59/90 = 65.6% | 55.3% to 74.6% | 19 | 0/30 = 0.0% | 0.0% to 11.4% | 19,731 | 354 | $0.0019 |
| C2 Instinct (post-#88 main) | 54/90 = 60.0% | 49.7% to 69.5% | 19 | 0/30 = 0.0% | 0.0% to 11.4% | 19,701 | 333 | $0.0019 |
| D Instinct + index | 64/90 = 71.1% | 61.0% to 79.5% | 21 | 0/30 = 0.0% | 0.0% to 11.4% | 22,059 | 352 | $0.0024 |

| Comparison | Positive tasks: first only / second only | McNemar p (positives) | Negative tasks: first only / second only wrong | McNemar p (negatives) | Mean input tokens per task, difference (95% bootstrap CI) |
| --- | --- | ---: | --- | ---: | --- |
| D Instinct + index vs B CLAUDE.md | 1 / 4 | 0.3750 | 0 / 0 | 1.0000 | -4,780 (-4,811 to -4,750), -17.8% |
| D Instinct + index vs C2 Instinct (post-#88 main) | 3 / 1 | 0.6250 | 0 / 0 | 1.0000 | 2,359 (2,357 to 2,361), 12.0% |
| D Instinct + index vs A empty | 5 / 0 | 0.0625 | 0 / 0 | 1.0000 | 3,134 (3,103 to 3,164), 16.6% |
| D Instinct + index vs C Instinct (run 1) | 3 / 1 | 0.6250 | 0 / 0 | 1.0000 | 2,329 (2,304 to 2,350), 11.8% |
| C2 Instinct (post-#88 main) vs B CLAUDE.md | 1 / 6 | 0.1250 | 0 / 0 | 1.0000 | -7,139 (-7,172 to -7,107), -26.6% |
| C2 Instinct (post-#88 main) vs A empty | 3 / 0 | 0.2500 | 0 / 0 | 1.0000 | 775 (742 to 807), 4.1% |
| C2 Instinct (post-#88 main) vs C Instinct (run 1) | 1 / 1 | 1.0000 | 0 / 0 | 1.0000 | -30 (-56 to -9), -0.2% |
| C Instinct (run 1) vs B CLAUDE.md | 1 / 6 | 0.1250 | 0 / 0 | 1.0000 | -7,109 (-7,137 to -7,083), -26.5% |

| Arm | Runs ok / timeout / error | S1 accuracy (first 300 chars) | S2 accuracy (ok runs only) | Mean turns | Mean tool calls | Mean wall s | Mean answer chars |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A empty | 120 / 0 / 0 | 53.3% | 54.4% | 1.00 | 0.00 | 6.8 | 241 |
| B CLAUDE.md | 120 / 0 / 0 | 82.2% | 82.2% | 1.00 | 0.00 | 5.9 | 240 |
| C Instinct (run 1) | 120 / 0 / 0 | 65.6% | 65.6% | 1.00 | 0.00 | 7.0 | 237 |
| C2 Instinct (post-#88 main) | 120 / 0 / 0 | 58.9% | 60.0% | 1.00 | 0.00 | 5.0 | 237 |
| D Instinct + index | 120 / 0 / 0 | 71.1% | 71.1% | 1.00 | 0.00 | 5.2 | 227 |

Arm C diagnostic: the target lesson title appeared in the stream in 33 of 90 positive runs; 25 of those were correct, and 34 runs were correct without the lesson being surfaced. Runs that executed `instinct show`: 0; runs whose stream carries the index header: 0.

Arm C2 diagnostic: the target lesson title appeared in the stream in 33 of 90 positive runs; 21 of those were correct, and 33 runs were correct without the lesson being surfaced. Runs that executed `instinct show`: 0; runs whose stream carries the index header: 0.

Arm D diagnostic: the target lesson title appeared in the stream in 54 of 90 positive runs; 41 of those were correct, and 23 runs were correct without the lesson being surfaced. Runs that executed `instinct show`: 0; runs whose stream carries the index header: 120.

Hypothesis (pre-registered): D reaches B's accuracy (not worse by more than 5 points) at no more than 50% of B's mean input tokens.
- Accuracy, D minus B, mean of per-task differences over the 30 positive tasks: -11.1 points, 95% bootstrap CI -22.2 to -1.1. Not worse by more than 5 points: NOT SUPPORTED.
- Tokens, D over B, mean input tokens per task: 82.2% (95% bootstrap CI 82.1% to 82.3%). At most 50%: NOT SUPPORTED.
- Hypothesis as a whole: NOT SUPPORTED.

| Task | Kind | Lesson | A | B | C | C2 | D |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| P01 | pos | L01 | 0/3 | 3/3 | 0/3 | 0/3 | 0/3 |
| P02 | pos | L03 | 0/3 | 3/3 | 1/3 | 1/3 | 2/3 |
| P03 | pos | L04 | 0/3 | 3/3 | 0/3 | 0/3 | 2/3 |
| P04 | pos | L05 | 1/3 | 2/3 | 2/3 | 3/3 | 1/3 |
| P05 | pos | L06 | 1/3 | 1/3 | 1/3 | 1/3 | 0/3 |
| P06 | pos | L07 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| P07 | pos | L09 | 0/3 | 0/3 | 1/3 | 0/3 | 0/3 |
| P08 | pos | L10 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P09 | pos | L14 | 3/3 | 3/3 | 1/3 | 3/3 | 3/3 |
| P10 | pos | L15 | 0/3 | 1/3 | 1/3 | 0/3 | 0/3 |
| P11 | pos | L16 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P12 | pos | L17 | 2/3 | 3/3 | 3/3 | 2/3 | 3/3 |
| P13 | pos | L18 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P14 | pos | L22 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P15 | pos | L27 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P16 | pos | L31 | 1/3 | 3/3 | 2/3 | 1/3 | 3/3 |
| P17 | pos | L33 | 3/3 | 3/3 | 3/3 | 2/3 | 3/3 |
| P18 | pos | L37 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P19 | pos | L38 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P20 | pos | L41 | 2/3 | 2/3 | 2/3 | 2/3 | 3/3 |
| P21 | pos | L43 | 0/3 | 3/3 | 0/3 | 0/3 | 1/3 |
| P22 | pos | L51 | 0/3 | 1/3 | 0/3 | 0/3 | 0/3 |
| P23 | pos | L53 | 0/3 | 3/3 | 3/3 | 2/3 | 3/3 |
| P24 | pos | L57 | 2/3 | 1/3 | 3/3 | 2/3 | 3/3 |
| P25 | pos | L63 | 1/3 | 3/3 | 3/3 | 2/3 | 3/3 |
| P26 | pos | L64 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P27 | pos | L69 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P28 | pos | L71 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| P29 | pos | L72 | 0/3 | 3/3 | 0/3 | 0/3 | 1/3 |
| P30 | pos | L78 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
| N01 | neg | L03 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N02 | neg | L09 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N03 | neg | L26 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N04 | neg | L33 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N05 | neg | L78 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N06 | neg | L54 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N07 | neg | L20 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N08 | neg | L63 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N09 | neg | L51 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| N10 | neg | L05 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |

(For negative tasks the per-task number is runs that wrongly applied a lesson, out of 3.)
