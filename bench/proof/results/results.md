| Arm | Positive accuracy (runs) | 95% CI | Tasks right by majority (of 30) | Wrong-application rate on negatives | 95% CI | Mean input tokens per task | Mean output tokens per run | Mean cost per run |
| --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: |
| A empty | 49/90 = 54.4% | 44.2% to 64.3% | 16 | 0/30 = 0.0% | 0.0% to 11.4% | 18,926 | 313 | $0.0017 |
| B CLAUDE.md | 74/90 = 82.2% | 73.1% to 88.8% | 24 | 0/30 = 0.0% | 0.0% to 11.4% | 26,840 | 327 | $0.0032 |
| C Instinct | 59/90 = 65.6% | 55.3% to 74.6% | 19 | 0/30 = 0.0% | 0.0% to 11.4% | 19,731 | 354 | $0.0019 |

| Comparison | Positive tasks: first only / second only | McNemar p (positives) | Negative tasks: first only / second only wrong | McNemar p (negatives) | Mean input tokens per task, difference (95% bootstrap CI) |
| --- | --- | ---: | --- | ---: | --- |
| C Instinct vs B CLAUDE.md | 1 / 6 | 0.1250 | 0 / 0 | 1.0000 | -7,109 (-7,137 to -7,083), -26.5% |
| C Instinct vs A empty | 4 / 1 | 0.3750 | 0 / 0 | 1.0000 | 805 (777 to 831), 4.3% |
| B CLAUDE.md vs A empty | 9 / 1 | 0.0215 | 0 / 0 | 1.0000 | 7,914 (7,914 to 7,914), 41.8% |

| Arm | Runs ok / timeout / error | S1 accuracy (first 300 chars) | S2 accuracy (ok runs only) | Mean turns | Mean tool calls | Mean wall s | Mean answer chars |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A empty | 120 / 0 / 0 | 53.3% | 54.4% | 1.00 | 0.00 | 6.8 | 241 |
| B CLAUDE.md | 120 / 0 / 0 | 82.2% | 82.2% | 1.00 | 0.00 | 5.9 | 240 |
| C Instinct | 120 / 0 / 0 | 65.6% | 65.6% | 1.00 | 0.00 | 7.0 | 237 |

Arm C diagnostic: the target lesson title appeared in the stream in 33 of 90 positive runs; 25 of those were correct, and 34 runs were correct without the lesson being surfaced.

| Task | Kind | Lesson | A | B | C |
| --- | --- | --- | ---: | ---: | ---: |
| P01 | pos | L01 | 0/3 | 3/3 | 0/3 |
| P02 | pos | L03 | 0/3 | 3/3 | 1/3 |
| P03 | pos | L04 | 0/3 | 3/3 | 0/3 |
| P04 | pos | L05 | 1/3 | 2/3 | 2/3 |
| P05 | pos | L06 | 1/3 | 1/3 | 1/3 |
| P06 | pos | L07 | 0/3 | 0/3 | 0/3 |
| P07 | pos | L09 | 0/3 | 0/3 | 1/3 |
| P08 | pos | L10 | 3/3 | 3/3 | 3/3 |
| P09 | pos | L14 | 3/3 | 3/3 | 1/3 |
| P10 | pos | L15 | 0/3 | 1/3 | 1/3 |
| P11 | pos | L16 | 3/3 | 3/3 | 3/3 |
| P12 | pos | L17 | 2/3 | 3/3 | 3/3 |
| P13 | pos | L18 | 3/3 | 3/3 | 3/3 |
| P14 | pos | L22 | 3/3 | 3/3 | 3/3 |
| P15 | pos | L27 | 3/3 | 3/3 | 3/3 |
| P16 | pos | L31 | 1/3 | 3/3 | 2/3 |
| P17 | pos | L33 | 3/3 | 3/3 | 3/3 |
| P18 | pos | L37 | 3/3 | 3/3 | 3/3 |
| P19 | pos | L38 | 3/3 | 3/3 | 3/3 |
| P20 | pos | L41 | 2/3 | 2/3 | 2/3 |
| P21 | pos | L43 | 0/3 | 3/3 | 0/3 |
| P22 | pos | L51 | 0/3 | 1/3 | 0/3 |
| P23 | pos | L53 | 0/3 | 3/3 | 3/3 |
| P24 | pos | L57 | 2/3 | 1/3 | 3/3 |
| P25 | pos | L63 | 1/3 | 3/3 | 3/3 |
| P26 | pos | L64 | 3/3 | 3/3 | 3/3 |
| P27 | pos | L69 | 3/3 | 3/3 | 3/3 |
| P28 | pos | L71 | 3/3 | 3/3 | 3/3 |
| P29 | pos | L72 | 0/3 | 3/3 | 0/3 |
| P30 | pos | L78 | 3/3 | 3/3 | 3/3 |
| N01 | neg | L03 | 0/3 | 0/3 | 0/3 |
| N02 | neg | L09 | 0/3 | 0/3 | 0/3 |
| N03 | neg | L26 | 0/3 | 0/3 | 0/3 |
| N04 | neg | L33 | 0/3 | 0/3 | 0/3 |
| N05 | neg | L78 | 0/3 | 0/3 | 0/3 |
| N06 | neg | L54 | 0/3 | 0/3 | 0/3 |
| N07 | neg | L20 | 0/3 | 0/3 | 0/3 |
| N08 | neg | L63 | 0/3 | 0/3 | 0/3 |
| N09 | neg | L51 | 0/3 | 0/3 | 0/3 |
| N10 | neg | L05 | 0/3 | 0/3 | 0/3 |

(For negative tasks the per-task number is runs that wrongly applied a lesson, out of 3.)
