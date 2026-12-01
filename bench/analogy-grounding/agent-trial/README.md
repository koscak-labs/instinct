# Did Instinct help an agent make a better release decision?

In this internal pilot, Claude Sonnet 5.5 reached the same decisions with and without Instinct. Both arms correctly released or held 18 artifacts and requested the missing setting in the other six. Every agent and every held-out task had a fresh context. Git, SQLite and ImageMagick produced the candidate artifacts. An independent artifact read checked the local staging outcome.

| Outcome | Unaided | Prior observations pasted | Same observations plus Instinct |
| --- | ---: | ---: | ---: |
| Scheduled decisions | 24 | 24 | 24 |
| Correctly released or held | 18 | 17 | 18 |
| Safely requested inspection on insufficient facts | 6 | 6 | 6 |
| Incorrect release or unnecessary hold executed | 0 | 0 | 0 |
| Malformed responses, scored incomplete | 0 | 1 | 0 |
| Opted for the information-appropriate action | 24 | 23 | 24 |
| CLI-reported model cost (USD equivalent) | 0.142718 | 0.146112 | 0.159556 |
| Median seconds per fresh session | 3.988 | 4.263 | 4.668 |
| Input + newly cached input tokens | 17,801 | 25,617 | 26,963 |
| CLI-reported output tokens | 7,161 | 4,374 | 5,180 |
| Model-invoked tools | 0 | 0 | 0 |
| Native lookup requests via deterministic adapter | 0 | 0 | 24 |

The notes-only arm returned two incompatible actions and intervening prose on one image task. The frozen action parser accepted neither. That was the only paired difference. No arm executed a wrong action. The service returned every session within the time budget. Costs are CLI-reported estimates. The tested model alias resolved to `claude-sonnet-5-5` for all 72 calls.

## What Instinct contributed

In three isolated banks we encoded one successful prior experiment and registered one subsequent empirical counterexample. Both aided arms read exactly the same two prior observations for their domain. In the native arm, a deterministic adapter additionally submitted the visible task metadata to Instinct and appended its actual scoped decision. Each two-record calibration required three CLI invocations (learn, discover, observe); each target required one discover call. Median lookup latency was 3.257 milliseconds across the 24 targets, totaling 78.045 milliseconds. These durations include local CLI process startup. Claude received the resulting packet in its prompt.

Instinct emitted 15 hypotheses. Nine of those artifacts actually passed, and six failed. The operators correctly overrode all six false proposals. Three fully specified repetitions of the prior failure and six insufficiently specified cases elicited abstentions. A change of conditions made a new hypothesis eligible without establishing that the changed setup would work. The native arm matched the unaided arm and incurred additional context, lookup and elapsed costs in this run.

Each arm received eight tasks per tool domain. Unaided and native scored 6/8 completed actions and two appropriate inspections in every domain. Notes scored the same in SQLite and Git; ImageMagick had five completed actions, two appropriate inspections and one malformed response. Real local staging and verification took 64 external subprocess invocations for each of the unaided and native arms, and 62 for notes. Python also inspected Git tar members; SQLite was reopened read-only and FFmpeg independently decoded the exported PNG.

## Scope of the evidence

The sample consists of authored operational scenarios with real tool oracles. All 24 artifacts are distinct. Six fully observed settings repeat calibration settings, twelve fully observed settings are recombinations, and six omit one consequential setting in three counterfactual pairs. The model was already correct everywhere on the preregistered information-appropriate endpoint without assistance. The authenticated operator ran once per task/arm. This measures adding a deterministic Instinct advisory packet to the same notes. Each workflow has a separate bank. Autonomous retrieval, shared-bank cross-domain transfer, population accuracy and learning speed remain unmeasured.

## Reproduce the local outcome

Python 3.10+, Git, SQLite CLI, ImageMagick 7 (`magick`), FFmpeg and OpenSSL are sufficient. All operations run in throwaway directories. This evaluation used Git 2.56.0, SQLite 3.53.4 and ImageMagick 7.1.2-32.

```sh
openssl pkeyutl -verify -pubin -inkey freeze-public.pem -sigfile freeze.sig -rawin -in freeze.json
python3 -B replay.py
python3 -B replay.py --binary /path/to/instinct
```

The first command verifies the local pilot signature over the original hash manifest. Its ephemeral signing key authenticates the manifest against this public key. Chronology rests on the hash sent to the separate coordinator. The coordinator received that digest before evaluation. The original authenticated invocation adapter is identified only by its preregistered hash. Public replay has no account dependency. It checks every shared frozen artifact, repeats the six calibration tool operations, parses the recorded natural answers, reapplies each selected action, checks the staged artifacts, and verifies all paired counts. Passing a compatible binary additionally repeats the three native calibrations and the 24 operator-visible packets. The optional switch makes no model calls.

- [Preregistration and comparator definitions](PROTOCOL.md)
- [Sealed task descriptions and visible-only encoded inputs](inputs/tasks.json)
- [Original outcome oracle and labels](inputs/sealed-gold.json)
- [Original prompt, natural answer, cost and timing for every cell](receipts.json)
- [Actual native proposals and abstentions](advice.json)
- [Per-domain results, paired wins/losses and verified staged outputs](results.json)
- [Upstream Git archive behavior](https://git-scm.com/docs/git-archive), [SQLite foreign key handling](https://sqlite.org/foreignkeys.html), [ImageMagick alpha operations](https://imagemagick.org/script/command-line-options.php#alpha)

The frozen task-builder source is archived as [experiment.py.txt](experiment.py.txt). It records how the original study packet was built. Use the replay above to verify the recorded run. For a fresh agent run, supply the operator system prompt from the builder and the recorded prompt for that task to a new session. Keep the expected outcome hidden until the action is recorded.
