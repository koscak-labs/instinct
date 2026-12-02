# Look up a check in a bank of 2,000 lessons

When a lesson's lexical score is too weak and its embedding doesn't support the match, the ranker already has grounds to skip it. The original implementation still tokenized the lesson's situation, title and tags before moving on. Moving that existing rejection earlier removes that work. The ranking thresholds, shadowed lessons and spelling fallback are the same.

We compared optimized Linux binaries before and after the change on the same local bank. The `decide` command starts a new process per query. Six queries should select a known lesson and two should abstain. Each runs three times with alternating binary order across queries. The first cycle warms the index. The comparison checks the full output bytes on every query as well as which lesson wins. It fails on an incorrect selection, including unexpected silence.

| Local measurement | Before, median milliseconds | After, median milliseconds |
| --- | ---: | ---: |
| First comparison | 28.82 | 10.72 |
| Repeat | 62.48 | 23.62 |

All 24 paired outputs matched in each run, including six quiet outputs. Each median covers 16 timed calls. This is roughly 2.6× faster on this synthetic workload. The shared machine's absolute times varied. These are warm-index, lexical-only CLI measurements. Actual latency depends on the bank, machine, query and optional embedding provider.

Run the comparison with two release binaries. The last revision before the change was `d61d49f`.

```sh
python3 bench/premortem/lookup-speed/compare.py /path/to/old/instinct /path/to/new/instinct
```
