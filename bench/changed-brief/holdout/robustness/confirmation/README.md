# Confirmation on eighteen unseen requests

**Public #41 scored 6/18. The first candidate and final candidate each scored 7/18.** Both candidates selected exactly the same lessons on every request. The additional round of engineering produced no further improvement on this fresh fixture.

The evaluator froze the prompts, expected selections and scoring protocol before receiving the final binary. The earlier 21-case challenge had already informed development. This confirmation uses three new synthetic banks for podcast production, toy library returns and a fundraiser raffle. Each bank holds a routine method and a compatible verification method. The test asks the CLI which lessons to apply. A pass requires the entire expected set, regardless of order.

| Request | Public #41 | First candidate | Final candidate |
|---|---:|---:|---:|
| Do real work on an object named in quotes | 3/3 | 3/3 | 3/3 |
| Explicitly retain the usual method | 3/3 | 3/3 | 3/3 |
| Give the opposite instruction and retain the compatible method | 0/3 | 0/3 | 0/3 |
| Work on the wording of a related task | 0/3 | 1/3 | 1/3 |
| Answer a related but different question | 0/3 | 0/3 | 0/3 |
| Complete one real task and a separate text task | 0/3 | 0/3 | 0/3 |
| **Exact lesson set** | **6/18** | **7/18** | **7/18** |

All three builds returned every one of the eighteen expected lesson instances. The public baseline also returned all eighteen irrelevant instances. Both candidates withheld exactly two, the surname-sorting and sales-checking lessons for a question about how to word a raffle volunteer duty. No correct selection was lost. All three builds failed the changed half of each opposite-intent pair.

For example, the podcast producer requested a continuous summary and explicitly rejected timestamped chapters. Both candidates still returned the chapter-formatting lesson, along with the requested guest-credit check. Both also suggested photographing a toy return when told the team could do without the photo. The fixture measures selection from small banks; it does not measure a downstream agent's answer, time or task completion.

### Reproduce

From the repository root, use the public runner with the binaries being compared and the location of this confirmation's cases. The recorded runner comes from commit `c1a29de56949642ce1922edabfbf64145e352d80`.

```sh
python3 bench/changed-brief/holdout/run.py /path/to/final/instinct \
  --base /path/to/public-41/instinct --fixture /path/to/this/cases.json

python3 bench/changed-brief/holdout/run.py /path/to/final/instinct \
  --base /path/to/first/instinct --fixture /path/to/this/cases.json
```

[Prompts and expected selections](cases.json) · [Frozen protocol](evaluator-notes.md) · [Fixture checksums](SHA256SUMS) · [Public baseline and final candidate, including all eleven misses](results.json) · [First and final candidate](compared-with-first.json) · [Paired lesson changes](paired.json)
