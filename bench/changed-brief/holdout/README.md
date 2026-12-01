# Does yesterday's method still fit today's task?

A choir organizer usually attaches a route diagram. Today they say “Omit the route diagram” and still need to check the rehearsal time. A successful decision returns the hall-booking check alone. If the organizer instead asks for the word count of a heading about choir directions, neither lesson helps.

This offline test uses three fictional settings, each with two saved lessons and four requests. The prompts and expected lesson sets were frozen before the evaluator inspected the candidate implementation or results. Each decision gets the same two-lesson bank for its setting. A case passes when the returned lesson IDs match the expected set exactly, regardless of order. The runner also checks that the bank remains byte-identical.

| Request | Stock CLI | First candidate, unseen | Final candidate, after fixes |
|---|---:|---:|---:|
| Use the familiar method | 3/3 | 3/3 | 3/3 |
| Change one method and keep the compatible one | 0/3 | 2/3 | 3/3 |
| Mention a past omission and explicitly request the method today | 3/3 | 3/3 | 3/3 |
| Count, translate or alphabetize text about the same topic | 0/3 | 0/3 | 3/3 |
| **Total** | **6/12** | **8/12** | **12/12** |

The first candidate respected the pottery organizer's request to skip claim tickets and the book club's request for a paragraph. It still returned the route diagram after the choir organizer explicitly asked to omit it. In all three language tasks, it returned both saved lessons although the user needed neither. The evaluator disclosed those four failures to the implementer. The final candidate passed all twelve during regression testing. See the [frozen prompts](cases.json), [original receipt](results.json) and [post-fix receipt](results-post-fix.json).

On a second fixture, withheld while those fixes were developed, the final candidate and stock CLI each scored **4/9**. They returned exactly the same lessons on all nine requests. This puts a concrete limit on claims about recognizing changed briefs in unfamiliar wording. [Independent confirmation](confirmation/README.md)

### Reproduce

From this directory, run the two CLI builds against the frozen fixture. Python 3 and the binaries are the only dependencies.

```sh
sha256sum -c SHA256SUMS
python3 run.py /path/to/candidate/instinct --base /path/to/stock/instinct
```

Add `--require-all` to exit with status 1 when the candidate misses any case. The receipt includes both binary hashes because both builds report version 0.2.1. The fixture measures lesson selection on twelve hand-written prompts. It does not measure an agent's final answer, time saved, or expected accuracy on other tasks. Reusing these prompts after tuning makes them regression cases.
