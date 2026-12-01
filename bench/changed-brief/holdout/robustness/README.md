# Does a saved lesson still fit a new request?

The public #41 build selected exactly the expected lessons on **10 of 21** previously unseen requests. The candidate selected them on **11 of 21**. Its one improvement came on a bicycle repair estimate: when the customer asked to keep the parts and labor breakdown *off* the estimate, the candidate set that lesson aside and still suggested checking supplier inventory. The other twenty decisions were identical across builds.

The evaluator fixed the twenty-one prompts, expected lessons and scoring rules before receiving the candidate binary. Three synthetic two-lesson banks cover bicycle repair estimates, museum object labels and community seed exchange packets. An independent repeat with the sealed first-candidate binary reproduced the full CLI receipt byte for byte. Each domain contributes one request per row below. A pass requires the exact expected set, ignoring order. Every decision ran through the stock CLI, and each bank remained byte-identical across its seven queries.

| Request | Public #41 | Candidate |
|---|---:|---:|
| Ordinary task | 3/3 | 3/3 |
| Explicitly retain the usual method | 3/3 | 3/3 |
| Explicitly change the method | 1/3 | 2/3 |
| Describe an old instruction and request the method today | 3/3 | 3/3 |
| Work on the wording of a related instruction | 0/3 | 0/3 |
| Answer a different question using related vocabulary | 0/3 | 0/3 |
| Complete one real task plus a separate text task | 0/3 | 0/3 |
| **Exact lesson set** | **10/21** | **11/21** |

The two builds returned all 24 expected lesson instances. Of the 18 lesson instances that should have stayed out, the base returned 15 and the candidate returned 14. The candidate added no irrelevant lessons and dropped no expected lessons. Both halves of an opposite-intent pair passed in one of three domains for the base and two of three for the candidate.

After the evaluator disclosed these cases, the final candidate passed all 21 in a regression run. On a further 18 withheld cases it tied the first candidate at 7/18. [Post-fix receipt](results-post-fix.json) · [Further confirmation](confirmation/README.md)

### What failed on first exposure

- **One changed brief.** The museum asked for dates in prose rather than as a timeline. Both builds still returned the timeline and catalogue lessons.
- **Six unrelated requests.** Editing a handbook sentence, spotting a typo, identifying a verb, distinguishing an estimate from an invoice, defining a label and counting packets each retrieved at least one irrelevant lesson.
- **Three mixed requests.** Both builds retrieved the appropriate verification lesson and an extra output-format lesson in all three domains.

The original #41 evaluation recorded 6/12 for its own stock comparator, 8/12 for its first candidate, and 12/12 after the four disclosed misses were addressed. Its separate nine-case confirmation recorded 4/9 for each build. Those earlier receipts use different cases and comparators. The 21-case comparison above uses public #41 as its baseline. It measures lesson selection in these synthetic two-lesson banks; downstream agent work and other domains remain unmeasured.

### Reproduce

Run the public holdout runner with both compiled binaries and the path to this fixture. Use the runner from commit `c1a29de56949642ce1922edabfbf64145e352d80` for the recorded comparison.

```sh
python3 bench/changed-brief/holdout/run.py /path/to/candidate/instinct \
  --base /path/to/public-41/instinct --fixture /path/to/this/cases.json
```

[Cases and expected decisions](cases.json) · [Frozen scoring protocol](evaluator-notes.md) · [Fixture checksums](SHA256SUMS) · [First-exposure CLI receipt and binary hashes](results.json) · [Row-level gains, losses and missed cases](paired.json)
