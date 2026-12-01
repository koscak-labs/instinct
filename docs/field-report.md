# Field report: 57 days on our own machine

Before Instinct was a public tool, a private prototype of it ran on our main workstation from 6 October to 1 December 2026. It served one developer's daily Claude Code work and a fleet of headless agents. This page has its numbers: what clearly worked, what did not, and what we changed in the public tool because of it.

The prototype is not the same engine. It ranked with embedding similarity, had a local language model judge each delivered lesson, and used its own hooks. One machine is not a controlled trial. The caveats at the end matter as much as the wins.

## The 57 days in numbers

| | |
| --- | --- |
| Lessons in the bank | 2,370, of which 773 were mined from transcripts |
| Lessons ever delivered | 401, or 17% of the bank |
| Prompts that received a lesson | 620, carrying 1,064 lessons |
| Tripwire checks that fired before a tool call | 16,785 |
| Outcomes recorded | 428 hits and 100 misses; 90 retracted as contaminated, leaving 355 and 83 |
| Delivered lessons labelled by the judge | 938, of which 28.4% were useful |

## What clearly worked

**Tripwires before risky commands.** The most common self-inflicted failure was an agent killing its own shell with a pattern like `pkill -f`. In the 14 days before tripwires went live there were 8.4 such killed shells a day. In the next two weeks there were 3.1 a day, and from early November 0.2 to 0.4 a day. Nothing else in the data moved this much.

**Suggest the fix, don't block.** When a tripwire refused a command, agents often retried the identical command. In those windows 13 to 17% of tool calls failed, against a base rate of 3.9%. When the tripwire instead carried the corrected command, the failure rate stayed between 2.6% and 5.2%.

**Close matches are useful, loose matches are noise.** The judge's useful share climbed with match strength: 10.7% below a similarity of 0.64, 23.2% between 0.70 and 0.75, and 60.5% at 0.80 or above.

## What did not work, or is not proven

**Precision came at the price of volume.** Raising the match threshold lifted the useful share from 26% to 63%. Useful deliveries a week fell from 194 to 29, then 21, then single digits. Each lesson was better, and almost none were delivered.

**Feedback dries up unless something asks for it.** 98% of the net hits were recorded in one week, while an automatic judge wrote verdicts back. In the 35 days after that, 18 hits and 7 misses were recorded in total. A lesson that never gets a verdict never becomes proven and never goes quiet.

**Mined lessons rarely paid off.** 773 lessons were mined from transcripts without a person or agent confirming them. They were delivered 4 times and earned 2 net hits.

**No measurable change in overall failure or correction rates.** The trailing tool-failure rate was 4.23% at the start and 4.20% at the end. After a lesson the judge called useful, the next prompt was a correction 24% of the time, against 26% after other lessons. An A/B test that withheld lesson text in half the sessions was too small to give a verdict.

## What we changed in the public tool

| Finding | In Instinct |
| --- | --- |
| Tripwires gave the clearest win | `instinct guard` runs before each tool call, matching the command or file path against saved lessons |
| Blocking made agents retry, a suggested fix did not | The guard never blocks. It adds the lesson and its method as context |
| Loose matches are noise | A lesson is delivered only when the situation shares two anchor words with it, and at most one lesson per prompt |
| Silence has a cost you cannot see | `instinct eval` lists lessons that never fired, with the `when` line to reword and a `dream` command to check it |
| Feedback dries up | `instinct settle` asks once per session for a hit or miss, and `instinct eval` lists every lesson delivered without a verdict |
| Lessons that keep failing should leave | A lesson with two misses and no hits, or three or more misses making up three quarters of its outcomes, goes quiet on its own |
| Unconfirmed lessons rarely help | Lessons are banked by an agent or a person after an outcome, not scraped in bulk |

## Caveats

- **Different engine.** The prototype used embedding similarity and a language model judge. The public tool ranks with BM25, uses embeddings only if you point it at your own model, and records outcomes from explicit hits and misses.
- **Hits are not independent evidence.** Most were written by the judge from its own labels or by an end-of-session hook. The 90 retractions removed known contamination, and some may remain.
- **The judge itself changed.** Its first rubric agreed with hand labels 33% of the time. A later re-judge put the true useful share at 22.4%, below the 28.4% in the ledger.
- **Gaps in the record.** Transcripts from several stretches were not retained, so correction rates use an upper-bound denominator. Failure rates are 14-day trailing snapshots, and call volume halved in mid-November. The nightly benchmark broke on 10 November and gave no usable signal after that.
- **One machine, one developer.** None of this is a controlled trial. It is what happened when we used our own tool every day.

This page reports aggregate counts only. No prompts, lesson texts or project names are included.
