# One flat memory file or an Instinct bank?

Many agent setups keep lessons in one markdown file (CLAUDE.md, AGENTS.md) and paste all of it into every prompt. [The relay control](../relay/README.md) showed that pasting one lesson ties with Instinct. One lesson is easy. This bench asks what happens with 80.

It is offline and deterministic. It makes no model calls. It measures what each arm puts in front of the agent. It does not measure whether a model then does the right thing.

## Run it

```sh
cargo run --release --locked --offline --example flatfile
```

A warm run takes about 1.3 seconds. A cold run, which also builds the `instinct` binary once, took about 17 seconds on the machine that produced these numbers. The example calls the real CLI 272 times, about 6 ms per call on average. It writes `results.tsv`, `results-queries.tsv`, `results-holdout.tsv`, `results-stale.tsv` and `flat-memory.md` into this folder. Two runs gave identical files.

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
| B k=1 | all 40 hit queries | 40 | 39 | 39 | 443 | 17,729 | 0 | 39 |
| B k=3 | all 40 hit queries | 40 | 39 | 39 | 933 | 37,308 | 42 | 39 |
| A flat file | exact | 10 | - | 10 | 22,957 | 229,570 | 790 | 10 |
| B k=1 | exact | 10 | 10 | 10 | 462 | 4,616 | 0 | 10 |
| B k=3 | exact | 10 | 10 | 10 | 890 | 8,903 | 9 | 10 |
| A flat file | inflected | 10 | - | 10 | 22,957 | 229,570 | 790 | 10 |
| B k=1 | inflected | 10 | 10 | 10 | 467 | 4,666 | 0 | 10 |
| B k=3 | inflected | 10 | 10 | 10 | 1,079 | 10,787 | 13 | 10 |
| A flat file | paraphrase | 20 | - | 20 | 22,957 | 459,140 | 1,580 | 20 |
| B k=1 | paraphrase | 20 | 19 | 19 | 422 | 8,447 | 0 | 19 |
| B k=3 | paraphrase | 20 | 19 | 19 | 881 | 17,618 | 20 | 19 |
| A flat file | unrelated (20) | 20 | - | - | 22,957 | 459,140 | 1,600 | 20 |
| B k=1 | unrelated (20) | 20 | - | - | 21 | 429 | 1 | 1 |
| B k=3 | unrelated (20) | 20 | - | - | 21 | 429 | 1 | 1 |
| A flat file | unrelated far (12) | 12 | - | - | 22,957 | 275,484 | 960 | 12 |
| B k=1 and k=3 | unrelated far (12) | 12 | - | - | 0 | 0 | 0 | 0 |
| A flat file | unrelated near (8) | 8 | - | - | 22,957 | 183,656 | 640 | 8 |
| B k=1 and k=3 | unrelated near (8) | 8 | - | - | 54 | 429 | 1 | 1 |

Across all 60 queries, A injected 1,377,420 bytes (22,957 each). B with `--k 1` injected 18,158 bytes (303 each, about 76 times less). B with `--k 3` injected 37,737 bytes (629 each, about 36 times less).

Recall in one line each:

| | exact | inflected | paraphrase | all 40 |
| --- | ---: | ---: | ---: | ---: |
| Instinct recall@1 | 10/10 | 10/10 | 19/20 | 39/40 (98%) |
| Instinct recall@3 | 10/10 | 10/10 | 19/20 | 39/40 (98%) |
| Flat file, lesson present | 10/10 | 10/10 | 20/20 | 40/40 |

These numbers are from the version that folds word forms in the trigger match (tests, testing and tested all count as test). The first run of this bench, before that change, scored recall@1 9/10 inflected, 13/20 paraphrase and 32/40 overall, with 232 bytes per query at `--k 1`. Exact wording, the unrelated queries and the stale-lesson rows did not change. The synonym groups (see Paraphrases below) then took paraphrase recall@1 from 14/20 to 19/20 and overall from 34/40 to 39/40, and moved the neighbours in the stale-lesson row.

Per-query rows are in [results-queries.tsv](results-queries.tsv).

### Stale lesson

Three `miss` feedbacks were recorded on one lesson, then the same question was asked again. [results-stale.tsv](results-stale.tsv) has the rows.

| Lesson | Before the misses | After, `--k 1` | After, `--k 3` | Flat file |
| --- | --- | --- | --- | --- |
| L16, date tests in UTC | top 1 | not returned. A different lesson, L44 (427 bytes), took its place | not returned. Three other lessons, L44, L21 and L19 (1,325 bytes), came back | still in the file, 22,957 bytes, unchanged |
| L63, canary new versions | top 1 | nothing returned | nothing returned | still in the file, 22,957 bytes, unchanged |

So the stale lesson stopped surfacing in both cases. In the L16 case the slot went to other lessons that matched on shared words. A flat file has no feedback path. The lesson stays until a person edits the file. The bench recorded the misses by hand. In real use someone, or the agent after checking the result, has to report them.

### Paraphrases

Instinct ships a table of synonym groups ([src/concepts.rs](../../src/concepts.rs), 72 groups from general software vocabulary: deploy, release, ship and rollout are one idea, and so are memory, RAM and OOM, or container and pod). The trigger gate maps each word to its group before it counts shared words, and BM25 expands the query with the members of its groups. `INSTINCT_CONCEPTS=0` turns both off. The table was written from general knowledge, not from these queries. A group that caused a false positive would have been removed.

The 20 paraphrases above were written before the table and are not a fair test of it: the six misses were the reason for it. So [holdout.tsv](holdout.tsv) holds 20 new paraphrases for 20 other lessons and 10 new unrelated queries, written before any of the code. The same bench ran with the groups off (`FLATFILE_CONCEPTS=0`) and on. Recall is at `--k 1`.

| Set | Groups off | Groups on |
| --- | ---: | ---: |
| Paraphrases, queries.tsv (20) | 14 | 19 |
| Paraphrases, holdout.tsv (20) | 4 | 7 |
| Unrelated far, queries.tsv (12), false positives | 0 | 0 |
| Unrelated near, queries.tsv (8), false positives | 1 | 1 |
| Unrelated far, holdout.tsv (5), false positives | 0 | 0 |
| Unrelated near, holdout.tsv (5), false positives | 0 | 0 |
| Exact and inflected (20) | 20 | 20 |

The one near false positive is the same query and the same lesson as before ("landing page", L75). The holdout is harder than the first set. 4 of 20 is what the old matcher gets on paraphrases that do not borrow the lesson's words, and 7 of 20 is what the groups add. 13 of 20 still get nothing, or the wrong lesson. Per-query rows are in [results-holdout.tsv](results-holdout.tsv).

Costs. On the holdout, 6 paraphrase queries got a wrong lesson at `--k 1` with the groups on (4 with them off), and the number of wrong lessons at `--k 3` rose from 9 to 20. On queries.tsv the extra lessons at `--k 3` went from 27 to 42, and L44 (quarantine flaky tests) now shows up as a neighbour of any query about a failing test, which is also why it replaced L10 in the stale-lesson row. A word like "land" was left out of the table because "landing page" would have joined the merge group.

## Where Instinct loses

- **Paraphrases.** 1 of 20 paraphrase queries still gets nothing back (L66: "revert" reaches "rollback", but the lesson title and context each share only one group with the query). On the holdout 13 of 20 get nothing or the wrong lesson. For those the agent gets no lesson at all. The flat file has the lesson in the prompt, and a model can match meaning that BM25 cannot. How often a model does that on a 23 KB file is not measured here.
- **Inflection.** All 10 inflected queries now hit. Before word forms were folded, L01 ("builds resolved a dependency" against "build resolves dependencies") missed. These 10 rewrites kept several words in their original form, so a query where every shared word changes form is still a harder test than this bench runs.
- **The 19 paraphrase hits are generous.** The paraphrases are hand-written and still share some rare words with the lesson (for example "backoff", "credential", "rewrite"). A stricter set with no shared content words would score lower.
- **False positive.** One unrelated query returned a lesson: "Design a color palette for the marketing landing page" returned L75 (smoke test the public URL) on the two words "landing" and "page". The 12 far queries returned nothing.
- **Extra lessons at `--k 3`.** For 40 hit queries `--k 3` injected 42 lessons that were not the target. The target was already first in all 39 hits, so `--k 3` added bytes and no recall in this set.
- **Presence is not use.** The flat file always contains the right lesson, so "present" is 40 of 40 by construction. Whether a model finds one lesson among 80 and follows it is the open question, and it needs model runs.

## What it shows

- By bytes, the gap is large. A flat file costs 22,957 bytes per query at 80 lessons and grows with every lesson. Instinct costs about 300 to 630 bytes per query. Rough arithmetic from the averages here (about 290 bytes per lesson in the flat file, 360 to 640 bytes per hit in Instinct) puts the break-even at a handful of lessons. That is arithmetic, not a separate run.
- By coverage, the flat file wins. It never misses a lesson that exists. Instinct missed 1 of 40 on queries.tsv, which was written before the synonym groups, and 13 of 20 paraphrases on the holdout.
- On unrelated work, Instinct injected something for 1 of 20 queries. The flat file injects everything for 20 of 20.
- The recall in `target in top 1` is the part to watch: wording that matches the lesson works, and wording that does not often returns nothing. Optional Ollama embeddings are meant to help with this. They were not tested here.

## Caveats

- 80 lessons, 60 queries and a 30-query holdout, one author, one run. The author wrote the queries knowing the lessons. Treat the counts as a small sample, not a rate.
- The lessons are synthetic and tidy. Real lessons are messier.
- The bank has no hits, no project scope and no vectors.
- No model reads either arm. Bytes and ranks are measured. Outcomes are not.
- Flat-file formatting is compact. Another layout would change the A byte counts.
