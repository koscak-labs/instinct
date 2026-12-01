# One flat memory file or an Instinct bank?

Many agent setups keep lessons in one markdown file (CLAUDE.md, AGENTS.md) and paste all of it into every prompt. [The relay control](../relay/README.md) showed that pasting one lesson ties with Instinct. One lesson is easy. This bench asks what happens with 80.

It is offline and deterministic. It makes no model calls. It measures what each arm puts in front of the agent. It does not measure whether a model then does the right thing.

## Run it

```sh
cargo run --release --locked --offline --example flatfile
```

A warm run takes about 1.3 seconds. A cold run, which also builds the `instinct` binary once, took about 17 seconds on the machine that produced these numbers. The example calls the real CLI 332 times (the 60 queries, the two 30-query holdouts and the stale-lesson step), about 6 ms per call on average. It writes `results.tsv`, `results-queries.tsv`, `results-holdout.tsv`, `results-holdout2.tsv`, `results-stale.tsv` and `flat-memory.md` into this folder. Two runs gave identical files.

If the binary is somewhere else, set `FLATFILE_INSTINCT=/path/to/instinct`.

## What it uses

- [80 lessons](lessons.tsv), written by hand. Each has a title, when, found, how, evidence and sometimes reconsider. They cover build flags, test quirks, CI rules, review conventions and deploy steps. They are synthetic. The evidence lines are invented, not real incidents.
- [60 queries](queries.tsv), written by the same author after the lessons.
  - 40 should hit one specific lesson: 10 **exact** (same words as the lesson), 10 **inflected** (same words, other forms: tests/test, builds/build), 20 **paraphrase** (different words).
  - 20 should get nothing: 12 **far** (dinner, travel, poetry) and 8 **near** (software topics no lesson covers).
- Arm A, **flat file**: all 80 lessons rendered as one markdown file ([flat-memory.md](flat-memory.md), 22,957 bytes) and injected whole for every query.
- Arm B, **Instinct**: the same 80 lessons banked with `instinct bank` into a fresh `.hxdb` store. Each query goes to `instinct recall --k 1` and `--k 3`. The default offline BM25 recall is used. No embeddings, no project scope. The lessons are unverified candidates with no hits, which is how a new bank starts.

Bytes injected is the size of what the agent would read. For B it is the stdout of `recall`, which includes the strength and validity lines. For A it is the file size.

## Results

`target in top 1` is how many queries had the right lesson ranked first. `target in output` is how many had it anywhere in what was injected. Wrong lessons is the count of injected lessons that were not the target (for A, the other 79 or all 80).

| Arm | Group | Queries | Target in top 1 | Target in output | Mean bytes | Total bytes | Wrong lessons injected | Queries that inject something |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A flat file | all 40 hit queries | 40 | - | 40 | 22,957 | 918,280 | 3,160 | 40 |
| B k=1 | all 40 hit queries | 40 | 36 | 36 | 409 | 16,356 | 0 | 36 |
| B k=3 | all 40 hit queries | 40 | 36 | 36 | 499 | 19,973 | 8 | 36 |
| A flat file | exact | 10 | - | 10 | 22,957 | 229,570 | 790 | 10 |
| B k=1 | exact | 10 | 10 | 10 | 462 | 4,616 | 0 | 10 |
| B k=3 | exact | 10 | 10 | 10 | 648 | 6,479 | 4 | 10 |
| A flat file | inflected | 10 | - | 10 | 22,957 | 229,570 | 790 | 10 |
| B k=1 | inflected | 10 | 9 | 9 | 422 | 4,222 | 0 | 9 |
| B k=3 | inflected | 10 | 9 | 9 | 468 | 4,680 | 1 | 9 |
| A flat file | paraphrase | 20 | - | 20 | 22,957 | 459,140 | 1,580 | 20 |
| B k=1 | paraphrase | 20 | 17 | 17 | 376 | 7,518 | 0 | 17 |
| B k=3 | paraphrase | 20 | 17 | 17 | 441 | 8,814 | 3 | 17 |
| A flat file | unrelated (20) | 20 | - | - | 22,957 | 459,140 | 1,600 | 20 |
| B k=1 | unrelated (20) | 20 | - | - | 21 | 429 | 1 | 1 |
| B k=3 | unrelated (20) | 20 | - | - | 21 | 429 | 1 | 1 |
| A flat file | unrelated far (12) | 12 | - | - | 22,957 | 275,484 | 960 | 12 |
| B k=1 and k=3 | unrelated far (12) | 12 | - | - | 0 | 0 | 0 | 0 |
| A flat file | unrelated near (8) | 8 | - | - | 22,957 | 183,656 | 640 | 8 |
| B k=1 and k=3 | unrelated near (8) | 8 | - | - | 54 | 429 | 1 | 1 |

Across all 60 queries, A injected 1,377,420 bytes (22,957 each). B with `--k 1` injected 16,785 bytes (280 each, about 82 times less). B with `--k 3` injected 20,402 bytes (340 each, about 67 times less).

Recall in one line each:

| | exact | inflected | paraphrase | all 40 |
| --- | ---: | ---: | ---: | ---: |
| Instinct recall@1 | 10/10 | 9/10 | 17/20 | 36/40 (90%) |
| Instinct recall@3 | 10/10 | 9/10 | 17/20 | 36/40 (90%) |
| Flat file, lesson present | 10/10 | 10/10 | 20/20 | 40/40 |

These numbers are from the version that folds word forms in the trigger match (tests, testing and tested all count as test). The first run of this bench, before that change, scored recall@1 9/10 inflected, 13/20 paraphrase and 32/40 overall, with 232 bytes per query at `--k 1`. Exact wording and the unrelated queries did not change. The synonym groups and rare-word gate (see below) then took paraphrase recall@1 to 18/20 and overall to 38/40, and moved the neighbours in the stale-lesson row.

Since 0.3.4, recall stays silent when the best match is weak or not clearly ahead of the next one (PR #88). On this bench that gives up 2 first-ranked hits (38 to 36 of 40) and removes the last wrong lesson on matching questions. On a blind set of 80 new questions (holdout4: 40 paraphrased, 40 with no matching lesson), it cut wrong deliveries from 18 to 5 while correct-first went from 33 to 31.

Per-query rows are in [results-queries.tsv](results-queries.tsv).

### Stale lesson

Three `miss` feedbacks were recorded on one lesson, then the same question was asked again. [results-stale.tsv](results-stale.tsv) has the rows.

| Lesson | Before the misses | After, `--k 1` | After, `--k 3` | Flat file |
| --- | --- | --- | --- | --- |
| L16, date tests in UTC | top 1 | not returned. A different lesson, L19 (445 bytes), took its place | not returned. Two other lessons, L19 and L10 (948 bytes), came back | still in the file, 22,957 bytes, unchanged |
| L63, canary new versions | top 1 | nothing returned | nothing returned | still in the file, 22,957 bytes, unchanged |

So the stale lesson stopped surfacing in both cases. In the L16 case the slot went to other lessons that matched on shared words. A flat file has no feedback path. The lesson stays until a person edits the file. The bench recorded the misses by hand. In real use someone, or the agent after checking the result, has to report them.

### Synonyms and the rare-word gate

Two engine changes are on by default, and each has its own off switch.

- **Synonym groups** (`INSTINCT_CONCEPTS=0` turns them off). A table of 72 groups from general software vocabulary ([src/concepts.rs](../../src/concepts.rs): deploy, release, ship and rollout are one idea, and so are memory, RAM and OOM, or container and pod). The trigger gate maps each word to its group before it counts shared words, and BM25 expands the query with the members of its groups. The table was written from general knowledge, not from these queries.
- **Rare-word gate** (`INSTINCT_RARE=0` turns it off). Of the two shared words the gate needs, at least one must be rare in the bank: in at most 10% of the lessons' trigger texts (when, title and tags). The threshold was fixed before the run and tried once. The gate is off in a bank with fewer than 20 lessons, where a document frequency means nothing.

[holdout.tsv](holdout.tsv) has 20 new paraphrases for 20 other lessons and 10 new unrelated queries, written before any of the code. Per-query rows are in [results-holdout.tsv](results-holdout.tsv). The arms, at `--k 1`, paraphrase queries only. Wrong means a lesson came back, but not the target.

| Arm | queries.tsv correct / wrong / nothing | holdout.tsv correct / wrong / nothing | holdout score |
| --- | ---: | ---: | ---: |
| Neither (`INSTINCT_CONCEPTS=0 INSTINCT_RARE=0`) | 14 / 0 / 6 | 4 / 4 / 12 | -4 |
| Rare-word gate only (`INSTINCT_CONCEPTS=0`) | 14 / 0 / 6 | 4 / 4 / 12 | -4 |
| Synonyms only (`INSTINCT_RARE=0`) | 19 / 0 / 1 | 7 / 6 / 7 | -5 |
| Synonyms + rare-word gate (default) | 18 / 1 / 1 | 8 / 5 / 7 | -2 |
| Synonyms, one literal shared word required (measured, dropped) | 18 / 1 / 1 | 5 / 7 / 8 | -9 |

The score is correct minus two times wrong on the holdout paraphrases, because a wrong lesson costs more than a missing one. Ties go to fewer wrong. The arm with the highest score is the default, provided the near and far false positives do not rise on either set and queries.tsv correct does not fall by more than 1 against the old default. The default scored highest. Its queries.tsv correct went up by 4.

False positives on the unrelated queries are the same in every arm: 0 on queries.tsv far (12), 1 on queries.tsv near (8), 0 on holdout far (5) and 0 on holdout near (5). The near one is "landing page" returning L75, which the rare-word gate does not stop because "landing" is rare in this bank.

What the gate does alone: nothing on this bench. The four wrong holdout lessons (L10 to L45, L26 to L41, L36 to L06, L65 to L75) pass it, so each shares a rare word with the lesson it returns. Combined with synonyms it removed one of the six wrong lessons and added one correct one, which is the whole difference between "synonyms only" and the default.

The first holdout has now been used to pick between arms three times (variant B, opt-in synonyms, this gate), so it is no longer a fresh test. [holdout2.tsv](holdout2.tsv) is a fresh one: 20 paraphrases for 20 other lessons and 5 far and 5 near queries, written by a separate agent that saw only lessons.tsv, not the code, the results or the earlier sets. It was committed before anything ran on it, and each arm ran once with no change in between. The rule, fixed before the run: synonyms plus the gate stay the default only if their holdout2 score is strictly higher than "neither" and the far and near false positives are not higher than with "neither". Per-query rows are in [results-holdout2.tsv](results-holdout2.tsv) (default arm).

| Arm | holdout2.tsv correct / wrong / nothing | holdout2 score | far / near false positives |
| --- | ---: | ---: | ---: |
| Neither (`INSTINCT_CONCEPTS=0 INSTINCT_RARE=0`) | 4 / 4 / 12 | -4 | 0 / 0 |
| Rare-word gate only (`INSTINCT_CONCEPTS=0`) | 4 / 4 / 12 | -4 | 0 / 0 |
| Synonyms only (`INSTINCT_RARE=0`) | 9 / 5 / 6 | -1 | 0 / 0 |
| Synonyms + rare-word gate (default) | 9 / 4 / 7 | +1 | 0 / 0 |

The default scores +1 against -4 for neither, with no false positive on the 10 unrelated queries, so it stays the default. It is still 4 wrong lessons out of 20 paraphrases, and the gap to synonyms only is one wrong lesson.

Costs: 5 holdout paraphrases still get a wrong lesson, and 1 on queries.tsv. At `--k 3` the extra, non-target lessons rose from 27 to 34 on queries.tsv and from 9 to 19 on the holdout, and L44 (quarantine flaky tests) turns up beside queries about a failing test. The first holdout chose between arms three times (see holdout2 below). A group word that is also a common everyday word is risky ("land" was left out of the merge group because "landing page" would have joined it).

## Where Instinct loses

- **Paraphrases.** 1 of 20 paraphrase queries still gets nothing back (L66) and 1 gets a wrong lesson, and on the [holdout](#synonyms-and-the-rare-word-gate) 7 of 20 get nothing and 5 get a wrong lesson. For those the agent gets no lesson at all. The flat file has the lesson in the prompt, and a model can match meaning that BM25 cannot. How often a model does that on a 23 KB file is not measured here.
- **Inflection.** All 10 inflected queries now hit. Before word forms were folded, L01 ("builds resolved a dependency" against "build resolves dependencies") missed. These 10 rewrites kept several words in their original form, so a query where every shared word changes form is still a harder test than this bench runs.
- **The 18 paraphrase hits are generous.** The paraphrases are hand-written and still share some rare words with the lesson (for example "backoff", "credential", "rewrite"). A stricter set with no shared content words would score lower.
- **False positive.** One unrelated query returned a lesson: "Design a color palette for the marketing landing page" returned L75 (smoke test the public URL) on the two words "landing" and "page". The 12 far queries returned nothing.
- **Extra lessons at `--k 3`.** For 40 hit queries `--k 3` injected 34 lessons that were not the target. The target was already first in all 38 hits, so `--k 3` added bytes and no recall in this set.
- **Presence is not use.** The flat file always contains the right lesson, so "present" is 40 of 40 by construction. Whether a model finds one lesson among 80 and follows it is the open question, and it needs model runs.

## What it shows

- By bytes, the gap is large. A flat file costs 22,957 bytes per query at 80 lessons and grows with every lesson. Instinct costs about 300 to 600 bytes per query. Rough arithmetic from the averages here (about 290 bytes per lesson in the flat file, 360 to 640 bytes per hit in Instinct) puts the break-even at a handful of lessons. That is arithmetic, not a separate run.
- By coverage, the flat file wins. It never misses a lesson that exists. Instinct missed 2 of 40 on queries.tsv (which was written before the synonym groups) and 12 of 20 paraphrases on the holdout.
- On unrelated work, Instinct injected something for 1 of 20 queries. The flat file injects everything for 20 of 20.
- The recall in `target in top 1` is the part to watch: wording that matches the lesson works, and wording that does not often returns nothing. Optional Ollama embeddings are meant to help with this. They were not tested here.

## Caveats

- 80 lessons, 60 queries and two 30-query holdouts, one author, one run. The author wrote the queries knowing the lessons. Treat the counts as a small sample, not a rate.
- The lessons are synthetic and tidy. Real lessons are messier.
- The bank has no hits, no project scope and no vectors.
- No model reads either arm. Bytes and ranks are measured. Outcomes are not.
- Flat-file formatting is compact. Another layout would change the A byte counts.
