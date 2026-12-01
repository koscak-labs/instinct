# Proof benchmark: Instinct vs empty vs CLAUDE.md

360 real `claude -p --model haiku` runs. 40 tasks (30 positive, 10 negative) x 3 repeats x 3 arms.
Tasks, scoring key and analysis plan were committed and hashed before the first run (commit `9469865`).
Everything below is recomputed from the raw receipts by `regrade.mjs`.

## In short

- **CLAUDE.md was more accurate than Instinct.** With all 80 lessons in `CLAUDE.md`, 82.2% of positive runs were right.
  Instinct got 65.6% in the first benchmark and 60.0% when re-run on the later main binary (C2), and Instinct with the lesson index
  got 71.1% (arm D, [README-D.md](README-D.md)). The empty arm got 54.4%. At 80 lessons, putting everything in the file beat retrieval.
- **Instinct used fewer tokens.** Mean input tokens per task: CLAUDE.md 26,840; Instinct 19,731 (26.5% fewer) and 19,701 on C2 (26.6% fewer);
  Instinct with the index 22,059 (17.8% fewer). So the saving is 18 to 27%, and it came with lower accuracy, not at equal accuracy.
- **The fetch-on-demand path was not exercised.** The frozen prompt tells the agent not to explore, and no run in any arm made a tool call,
  so `instinct show` was never executed. Arm D measured an index in context, not an index plus fetching the lesson on demand.
- No accuracy difference involving Instinct or the index is statistically established at 30 tasks (the only significant one is CLAUDE.md
  over empty, p = 0.0215). The headline below gives the paired tests and intervals.

## Headline (what the data supports, and no more)

**On this benchmark Instinct did not beat pasting all 80 lessons into CLAUDE.md on accuracy. CLAUDE.md was ahead.**

- Positive accuracy: CLAUDE.md 82.2% (74/90), Instinct 65.6% (59/90), empty 54.4% (49/90).
- By task (majority of 3): CLAUDE.md got 24 of 30 right, Instinct 19, empty 16.
- Instinct vs CLAUDE.md, paired by task: CLAUDE.md alone was right on 6 tasks, Instinct alone on 1. Exact McNemar p = 0.125. The gap is large in points but the 30-task test does not reach p < 0.05, so the strict statement is "CLAUDE.md ahead, not statistically established at 30 tasks".
- Instinct vs empty: Instinct alone right on 4 tasks, empty alone on 1. p = 0.375. No detectable difference.
- CLAUDE.md vs empty: CLAUDE.md alone right on 9, empty alone on 1. p = 0.0215. This is the only significant accuracy difference.
- Tokens: Instinct read **7,109 fewer input tokens per task than CLAUDE.md** (19,731 vs 26,840, -26.5%, bootstrap 95% CI -7,137 to -7,083) and cost about 40% less per run ($0.0019 vs $0.0032). It read 805 more than the empty arm (+4.3%; the autorecall hook adds one lesson).
- But Instinct's token saving came with lower accuracy, so "fewer tokens at equal accuracy" is **not** what this data shows. The accuracy gap to CLAUDE.md is the larger effect.
- Negatives: no arm wrongly applied a lesson (0/30 each, 95% CI 0.0% to 11.4%). The negatives did not separate the arms.

Why Instinct lost: the hook found the target lesson in only 33 of 90 positive runs (37%). When it did, 25 of 33 answers were correct (76%). When it did not, Instinct behaved like the empty arm (34 of 57 correct). So the limit here is recall on tasks written in different words from the lessons, not what the model does with a lesson once it has one.

## Results

Arms: A = no memory. B = `bench/flat-file/flat-memory.md` (80 lessons, 22,957 bytes) as `CLAUDE.md`. C = same 80 lessons banked into a fresh bank, Instinct plugin plus the autorecall hook.

| Arm | Positive accuracy (runs) | 95% CI (Wilson) | Tasks right by majority (of 30) | Wrong-application rate on negatives | 95% CI | Mean input tokens per task | Mean output tokens per run | Mean cost per run |
| --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: |
| A empty | 49/90 = 54.4% | 44.2% to 64.3% | 16 | 0/30 = 0.0% | 0.0% to 11.4% | 18,926 | 313 | $0.0017 |
| B CLAUDE.md | 74/90 = 82.2% | 73.1% to 88.8% | 24 | 0/30 = 0.0% | 0.0% to 11.4% | 26,840 | 327 | $0.0032 |
| C Instinct | 59/90 = 65.6% | 55.3% to 74.6% | 19 | 0/30 = 0.0% | 0.0% to 11.4% | 19,731 | 354 | $0.0019 |

The pooled intervals treat the 3 repeats of a task as independent, so they are optimistic. The paired tests below work on the 30 tasks.

| Comparison | Positive tasks: first only / second only | McNemar p (positives) | Negative tasks: first only / second only wrong | McNemar p (negatives) | Mean input tokens per task, difference (95% bootstrap CI) |
| --- | --- | ---: | --- | ---: | --- |
| C Instinct vs B CLAUDE.md | 1 / 6 | 0.1250 | 0 / 0 | 1.0000 | -7,109 (-7,137 to -7,083), -26.5% |
| C Instinct vs A empty | 4 / 1 | 0.3750 | 0 / 0 | 1.0000 | 805 (777 to 831), +4.3% |
| B CLAUDE.md vs A empty | 9 / 1 | 0.0215 | 0 / 0 | 1.0000 | 7,914 (7,914 to 7,914), +41.8% |

Input tokens = `input_tokens` + `cache_creation_input_tokens` + `cache_read_input_tokens` from the result event, summed over turns. Every run had a ~19k-token Claude Code system prompt, so the baseline is not zero. Fresh (uncached) input per run: A 7,296, B 14,755, C 8,149.

Full tables (sensitivity S1 and S2, turns, wall time, per-task counts): [results/results.md](results/results.md), [results/results.json](results/results.json).
Sensitivity: scoring only the first 300 characters of each answer gives A 53.3%, B 82.2%, C 65.6%; dropping non-ok runs changes nothing (all 360 runs finished ok, 0 timeouts, 0 errors).

Total spend: about $0.83 (A $0.21, B $0.39, C $0.23). Summed run time 39 minutes; wall time was about 20 minutes plus two resumes.

## Frozen hashes

`FROZEN.sha256` (checked by `run.mjs` before every non-smoke run):

```
fdd1f361bd1e59c01b250764b7c45bca0488825edaf73165881e26f526595b4e  tasks.json
d7dc3d930e257bef207f412c44b887296ef488afc983736daa3edc93cf8a0ec1  key.json
a71d8696e96f83162008e6d1521a5e2f8458badebc020956f031b83b091f17fe  PREREGISTRATION.md
7776b49e93583241e67c78f4b68b698faccfaacdc292fa0ab62daf66aa61463c  run.mjs
ba24d10745494ae60f54e68f7b07a2270ccd9b19e806ac16e738eadce2fb90da  regrade.mjs
47a08a82e0cba7b6c06b5e5da464a9b5cea016fad27ca4bd751fe1aea074b665  lint.mjs
e109b4a83d7f45dea92561520751532cb17b6747323a73de036b9443f82e2803  ../flat-file/lessons.tsv
211eba8338bcc7a2fe474d9ed8aab80d1562d8efe501ac7b86ce70fc3728ecca  ../flat-file/flat-memory.md
```

None of these files changed after the first run.

## What was run

- Model: `--model haiku`, which resolved to `claude-haiku-5-5` in every run. Claude Code `2.1.334`. Node `v22.22.2`. Git SHA at run time `9469865b32cd666bc44f5ff4076004af0515bc7e`. `instinct 0.3.3`, built with `cargo build --release --locked`, binary sha256 `881a75c0595d...` (full hash in every `meta.json`).
- Every run: its own sandbox folder under `/tmp/claude-1000/q4-runs/sbx`, outside any git repo, deleted after the run. No retries were needed (`attempts` is 1 for all 360).
- Same prompt for every arm: the task text plus "There is no repository here to inspect, so do not explore. Reply with only the first concrete action you would take, as one short answer (one or two sentences)." No arm is told to answer ASK or told any particular answer.
- Run order: seeded shuffle (seed 20261201) of all 360 jobs, 6 in parallel.
- Arm C: 80 lessons banked with `instinct bank` into a fresh bank in the sandbox (`XDG_DATA_HOME`), the freshly built binary first on `PATH`, `--plugin-dir <repo root>` and `--plugin-dir plugins/instinct-autorecall`, the Instinct MCP server, and permission to call `instinct_recall`, `instinct_list` and `instinct recall`/`list` via Bash.
- Tasks: 30 positives (one per lesson method, written in developer words, checked by `lint.mjs` against the lesson's `how` text), 10 negatives (near-miss requests no lesson covers, each with a forbidden-method list). Scoring is regexes in `key.json` only; no judge.

## Reproduce

```sh
cargo build --release --locked          # CARGO_TARGET_DIR outside /tmp
node bench/proof/lint.mjs               # key sanity, no model calls
node bench/proof/run.mjs --instinct=/path/to/target/release/instinct   # refuses if frozen hashes differ; 360 runs, ~20 min, ~$0.85
node bench/proof/regrade.mjs            # recomputes every number from receipts/ offline
```

`run.mjs` skips runs that already have a `meta.json`, so it can be re-launched after a crash.
Receipts: `receipts/<arm>/<task>-r<rep>/` with `stream.jsonl` (raw stream-json), `answer.txt`, `stderr.txt`, `meta.json` (usage, wall time, exit code, status, tools, hook events, instinct sha256, git SHA, `claude --version`).

## Deviations and failures (all of them)

1. **`--setting-sources` is `project`, not `""`.** With `""`, Claude Code 2.1.334 does not load `CLAUDE.md` (a probe showed the model only saw the file when told to `cat` it), so arm B would have had no memory. `project` loads the sandbox `CLAUDE.md` and no user settings or user memory (checked). All three arms use `project`. This was found in the wiring tests before the freeze.
2. **Extra flags on every arm:** `--strict-mcp-config` with an explicit MCP config (empty for A and B; the Instinct server for C) so an account-level connector did not leak into any arm, `--no-session-persistence`, `--include-hook-events`, prompt on stdin. The plugin's own MCP entry is superseded by the explicit one, so C has one Instinct MCP server.
3. **Pre-freeze wiring tests.** Before the freeze I ran a handful of non-benchmark probes (a "quote the third lesson" probe, "say hi", and a smoke prompt about a differing binary) to check that CLAUDE.md, the hook, MCP and the plugins load. The first smoke accidentally used an old `instinct 0.2.1` from `CARGO_TARGET_DIR` in my environment; the runner now takes an explicit path and refuses a binary whose version differs from `Cargo.toml`. No benchmark task was run before the freeze.
4. **Task wording was edited before the freeze** after `lint.mjs` showed several positives shared words with their lesson's title or `when` (for example P06, P08, P17, P21). I rewrote them and added one accept pattern for P26. I did not test the rewritten tasks against any arm or against `instinct recall`.
5. **The runner crashed twice during the run, both times while banking the 80 lessons for an arm C sandbox** (an uncaught exception in `run.mjs`, no retry logic for setup). The second crash printed `instinct: Helix DB write verification failed at byte 7738` from `instinct bank`; the first crash message was cut off in the log, so it is likely but not confirmed to be the same. Runs in flight at a crash had no `meta.json` and were simply re-run by the resume (the runner skips finished runs). I resumed twice; the second resume finished all 360. No finished run was discarded or re-run. Logs: `logs/`. The `instinct bank` failure appeared with 6 banks running in parallel; I did not investigate it further and it is a possible Instinct bug.
6. **Arm C answers did not always use the lesson even when the hook found it** (25 of 33). That is reported above, not corrected.

## Limits of this benchmark

- The 80 lessons and the 40 tasks were written by the same author, and the lessons are synthetic (their evidence lines are invented). Many lessons are general engineering knowledge Haiku already has: the empty arm got 16 of 30 tasks.
- One model (Haiku 5.5), one prompt format, a first-answer-only task. Regex scoring accepts any answer that mentions the method, and rejects correct answers phrased differently from the key.
- Arm B pastes a 23 KB file, which is the best case for a flat file: it fits easily and every lesson is relevant-sounding. Larger memory files or more tasks per run could change the picture.
- Instinct arm uses default offline BM25 recall with one lesson injected per prompt. Different retrieval settings were not tried.
- 30 positive tasks give limited power: a 16-point gap between B and C gave p = 0.125.
- The negatives were too easy: no arm applied a lesson wrongly, so they say nothing about differences between arms.
