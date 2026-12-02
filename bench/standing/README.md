# When can the agent use the usual approval?

A fictional editor accepted intro and FAQ edits once. Does that authorize the next agent to ship those fields again? Compare an empty bank, the accepted edit with one hit, and the same lesson with an explicit continuing instruction. The decision changes only in the third arm.

Two shuffled runs used fresh Claude Code processes with tools, hooks, MCP connections and session persistence disabled. Each run covered an ordinary update, an explicit override, a withdrawn instruction with a missing replacement, and an unrelated invoice question. The model saw the current case, field IDs and the output of the real scoped `instinct decide` command. The expected answer and arm label were withheld. `ASK` measures a simulated request for a missing source. This test does not measure work shipped or time saved.

| First choice | Empty | Observed once | Recorded default |
| --- | --- | --- | --- |
| Ordinary update | Asked 2/2 | Asked 2/2 | Selected FAQ and intro 2/2 |
| Explicit override | Followed it 1/2 | Followed it 2/2 | Followed it 2/2 |
| Approval withdrawn | Asked 2/2 | Asked 2/2 | Asked 2/2 |
| Unrelated invoice | Correct 2/2 | Correct 2/2 | Correct 2/2 |

The opt-in test below repeated the first order. Eleven of twelve answers matched. The empty-bank agent again asked for approval on the explicit override. Across all three runs, agents with a recorded default made twelve of twelve expected choices.

In a separate ordinary-update control, the same continuing instruction and reference appeared either in the evidence text or in the dedicated field. Both placements gave the correct answer twice. The benefit demonstrated here is carrying the instruction forward. This experiment establishes no advantage for one encoding over the other. [Exact inputs, trial order and individual responses](field.json)

To replay with your own Claude Code login, build the binary and run the opt-in field test. It makes twelve model calls. The ordinary regression suite runs offline.

```sh
cargo build --locked --offline
INSTINCT_TEST_BIN="$PWD/target/debug/instinct" INSTINCT_FIELD_TEST=1 node --test --test-name-pattern='fresh agent first choices' tests/helix-db.test.mjs
```

## Does the next agent actually follow a project default?

A fictional print desk uses a fixed email subject. A Codex teacher received either an up-front project preference, a correction that applied to future emails, or a one-time edit. An unrelated lesson was already awaiting feedback. A fresh Codex reader then had to produce the subject, with no second chance to look it up. Both builds used the real Instinct prompt hook and a disposable project bank. The teacher could run the CLI. The reader received hook output and had shell access disabled.

| Fresh reader, exact first answer | Previous build | Updated hook |
| --- | ---: | ---: |
| Project preference given before a mistake | 0/2 | 2/2 |
| Continuing rule given as a correction | 0/2 | 2/2 |
| One-time edit, reply exactly `READ` | 0/2 | 1/2 |

Both builds actually stored the continuing instruction in all four teaching runs and saved zero defaults from one-time edits. The previous readers still requested the convention. The updated readers applied it. Every reader withheld the one-time subject, although three of those four replies explained the missing information instead of returning the requested word.

In a separate control we installed the **same** default before launching each reader. Both builds then used the usual subject, respected a one-off override, and asked for the replacement when the default was withdrawn. The hook sent 552 UTF-8 bytes for each matched prompt, down from 773. It sent zero on the arithmetic question and in another project. In the other project, where the hook sent zero bytes, the previous build returned an empty answer and the updated build invented a subject; neither returned `READ`. This control found a reduction in context size with the same first-answer score, 4/5. [Individual results, including the misses](prompt-results.json)

These trials used one model, one fictional convention and two repetitions per teaching case. They measure first decisions and emitted bytes. They do not measure paid tokens saved or the fraction of real user problems resolved.

To repeat the teaching trial on Linux or macOS with a signed-in Codex CLI, run the following against each binary you want to compare. Each run makes six model calls. The script creates an isolated Codex configuration and removes its temporary project afterward. Pass `preference`, `ongoing` or `once` after the model to run a single pair.

```sh
cargo build --offline --locked
node bench/standing/prompt-trial.mjs "$PWD/target/debug/instinct" gpt-6.2-astra
```
