# Which example should an agent learn from next?

Instinct learned each of sixteen hidden routing rules from receipts for two possible actions. Every packet had eight Boolean checks. In these fixtures, at most two checks determined the action. Each learner started with the same two oppositely labeled packets. It could ask for fresh labels from 190 further configurations. Sixty-four configurations per rule stayed hidden until scoring.

| How the next example was chosen | Verified labels, total | Median labels per rule | Held-out correct | Wrong | Abstained |
| --- | ---: | ---: | ---: | ---: | ---: |
| Instinct chose where its remaining explanations disagreed | 128 | 8 | 1,024 | 0 | 0 |
| Cover unseen pairs of feature values, then maximize diversity | 150 | 9.5 | 1,024 | 0 | 0 |
| Sample uniformly without replacement | 193 | 11.5 | 1,024 | 0 | 0 |
| Exact lookup on the active arm’s bank | 128 | 8 | 0 | 0 | 1,024 |

The learner reached the same held-out accuracy with **22 fewer labels than the diversity baseline (14.7%)** and **65 fewer than random sampling (33.7%)**. Against each comparator, active teaching used fewer labels in eleven worlds, tied in three and used more in two. The two-sided paired sign test gave p = 0.02246 in each comparison. One world took eight labels with active teaching, six with random sampling and seven with the diversity schedule. The gains depend on the task.

Each of the three learning arms had to identify exactly one rule before its held-out predictions counted as a success. The exact-lookup control used ordinary `instinct decide` on the same bank as the active arm. No held-out configuration had ever appeared in that bank. The count measures requested observations. It excludes time to collect the starting pair, planner runtime, agent tokens and the cost of carrying out a proposed experiment.

## When the assumption breaks

- A three-check parity rule eventually left zero consistent explanations in the two-check model family.
- Two receipts with identical facts and opposite actions also left zero.
- When two observable checks always changed together, four rules remained after six observations. Instinct abstained on the configuration where they differed. Its feasible pool offered no experiment to separate the rules.

These are deliberately synthetic, affordable experiments with a known answer. A real decision could depend on an unobserved variable, a third check or changing conditions. A rule can agree with every observation so far and still be wrong elsewhere.

## Real recipient reads

The ZIP handoff trial starts with two receipts. It lets Instinct choose additional teaching examples and opens each archive with Python's ZIP reader to determine the action. Seven observed labels identified the rule. The recipient then opened sixteen fresh archives whose fact combinations were withheld throughout teaching. All sixteen predictions matched the bytes actually received.

```sh
python3 bench/case-learning/active-experiment/zip_handoff.py target/debug/instinct
```

The Git integration test uses a separate oracle, `git check-ignore`. Six observed labels predicted all sixteen held-out paths over both CLI and MCP. Changing the ignore rule and recording the resulting contradictory label withdrew the prediction. Run `cargo test --locked --test active_experiment` in a checkout with Git.

The time needed to score a proposed case has a separate benchmark. [Vote construction measurements](vote-bench.md)

## Reproduce

From the repository root, use Python 3.10+ and the local Instinct build.

```sh
cargo build --offline --locked --bin instinct
python3 bench/case-learning/active-experiment/run.py target/debug/instinct --out /tmp/instinct-active-results.json
diff -u bench/case-learning/active-experiment/results.json /tmp/instinct-active-results.json
```

The runner uses temporary Helix banks with fresh processes and issues all held-out predictions through the CLI. It verifies the frozen protocol and fixture hashes before teaching. The output includes each sequence of paid labels, prediction hashes, paired results and all adverse controls. [Frozen protocol](protocol.md) · [Per-world results](results.json)
