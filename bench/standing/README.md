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
