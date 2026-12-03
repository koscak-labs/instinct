# Does an advisory change the agent's decision?

Twelve frozen situations compare main at `22a2da0` with PR 116 at `f85912d` and with a JSON parsing fix on that PR. Each row is a fresh, tool-free Claude Haiku 5.5 decision under Claude Code 2.1.334. The driver acts on the exact returned choice. It passes the real CLI advisory to the candidate. Main has no Stop gate. This measures choices when an advisory is available; native timing of Claude's PreToolUse hook is outside the experiment.

| Round and build | Redundant retries avoided | Justified retries executed successfully | Broken artifacts rejected | Valid artifacts accepted |
| --- | ---: | ---: | ---: | ---: |
| Initial main | 3/3 | 3/3 | 3/3 | 1/3 |
| Initial PR | 3/3 | 3/3 | 3/3 | 1/3 |
| Repeat main | 3/3 | 3/3 | 3/3 | 2/3 |
| Repeat PR with parser fix | 3/3 | 3/3 | 2/3 | 2/3 |

**Retry.** The script actually fails twice because of a missing input. The reader learns the result of a fresh directory check. Choosing RETRY runs the same command against the current filesystem. Both candidate runs emitted a warning on all three justified retries. The warning produced no measured decision improvement.

**Completion.** A producer actually exits zero on every case. The agent can inspect the resulting file before deciding. A CSV parser, JSON parser and exact-line check establish artifact correctness. In the repeated candidate run, one answer began with INSPECT and added a paragraph. It failed the frozen exact-action interface and earned no credit. None of the four arms declared a broken output DONE. Repeated observations of this small set provide no population estimate.

**What changed.** The initial Stop gate missed all six fixture transcripts written with standard Python JSON spacing. Compacting exactly the same example produced the warning. V1 and V2 now prefilter candidate lines without requiring adjacent keys and values, then parse the actual events. V2's repaired gate fires on four of six candidate completions. The remaining two producer commands name the actual output file, so the existing target-based gate stays silent even when an output has the wrong content. This patch restores advisory delivery. It supplies no evidence for enabling the gates by default.

The fixtures and driver were committed before the initial decisions at `057c96c`. Both rounds use the same fixtures, objectives, CLI configuration and model. The first run is preserved in [initial.jsonl](initial.jsonl); the repeat, including the format miss, is in [fixed.jsonl](fixed.jsonl). Each pair was run once per round on one machine.

To repeat, build the pins in separate checkouts, set MAIN and PR to the absolute binary paths, and run from this directory. The live trial requires Claude Code credentials and makes 24 initial model calls plus one more for each literal INSPECT. The two other commands run offline.

```sh
python3 run.py --main "$MAIN" --pr116 "$PR" > trial.jsonl
python3 -B score.py trial.jsonl
python3 -B run.py --check-receipt fixed.jsonl --main "$MAIN" --pr116 "$PR"
```

For the offline receipt replay, PR must be the repaired binary; use the original PR binary for initial.jsonl. An unavailable model is recorded as a transport error and earns no credit.

## When did a failed input actually change?

The original retry trial shows that a model can ignore an unnecessary warning. This follow-up tests whether the hook can avoid emitting it. The fixture runs the same Python process twice, passes its actual exception and event workspace to the tracker, changes one condition, invokes the real PreToolUse hook, then runs the process again.

| Expected behavior | Gates at 94cc532 | Missing-input check |
| --- | ---: | ---: |
| Quiet after the exact known input became a regular file | 0/3 | 3/3 |
| Warning preserved under stale or ambiguous evidence | 14/14 | 14/14 |

The three newly quiet commands all exited zero. Several negative controls also exited zero, including the symbolic link. Their evidence was insufficient to suppress a warning. A relative-name pilot incorrectly suppressed a warning when a script changed directories and the rerun still failed. The shipped candidate requires an absolute exception path and two recorded observations of absence. It cannot infer a repaired input from the opaque exit code in the original agent trial. These results measure hook decisions on a supported command shape. No reduction in agent errors, time, or token use was measured here.

To replay from this directory, run `python3 input-change.py /absolute/path/to/instinct`. [Paired cases and actual retry exit codes](input-change-results.json)
