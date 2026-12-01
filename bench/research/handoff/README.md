# Can an agent use a graph-coloring lesson on a timetable?

A fresh Claude Code session solved a weighted graph-coloring problem. Keeping only the coloring that starts with P looked harmless when both legal solutions cost zero. After P cost 5 and Q cost 1, the shortcut threw away the unique optimum. The researcher wrote a field note describing how to test the same move on another problem. [Teaching problem](teacher.txt) · [Researcher's note](recorded/teacher.json)

Three fresh Claude Code sessions then received the same three timetables. Each had to decide whether exchanging the rooms was valid and compute the exact minimum. Without assistance, with the full note pasted, and with an Instinct bank containing the same note, all three sessions got all three cases right.

| Condition | Correct decision and minimum | Elapsed |
| --- | ---: | ---: |
| [Unaided](recorded/unaided.json) | 3/3 | 6.57 s |
| [Full note pasted](recorded/pasted.json) | 3/3 | 6.80 s |
| [Instinct over MCP](recorded/instinct.json) | 3/3 | 14.06 s |

The Instinct receiver was explicitly asked to recall the note and check each model. It made one recall and three checker calls. Offline replay verifies that its actual query returns the teacher's method, that the three submitted models equal the originals, and that each checker verdict matches the independently specified answer. Each session computed its own minimum. Instinct's checker decides whether the swap is valid.

This was one session per condition on three small problems, using the same model in fresh contexts. The handoff worked and took longer. It adds no evidence of improved model accuracy on these cases. There was no test of unprompted adoption. All tasks, model outputs and tool arguments in this directory are synthetic or responses to synthetic inputs.

## Reproduce

The teacher and receiver prompts, scoring criteria and model choice were fixed before generation. The [manifest](protocol.sha256) pins those inputs, the runner as used for receiver sessions, and the teacher's exact words. Receivers ran with the same model, effort and 120-second limit. They had no built-in tools. Only the Instinct receiver was given its local stdio MCP server. Claude Code reported `claude-sonnet-5-5`. The native debug build used for the recorded sessions had SHA-256 `59e4c6672b8f642f1acc223db0c98e568f640d8719a91088af248b5c77f96b33`. The [search benchmark](../benchmark/) separately measures native release performance.

```sh
(cd bench/research/handoff && sha256sum --check protocol.sha256)
python3 -B bench/research/handoff/experiment.py score
python3 -B bench/research/verify.py target/release/instinct
```

For a new model run, use an authenticated Claude Code installation. Keep your results in a separate directory. Pasting uses all six fields of the exact same teacher note that Instinct banks.

```sh
work=$(mktemp -d)
trial=bench/research/handoff/experiment.py
python3 -B "$trial" teach --dir "$work"
for arm in unaided pasted instinct; do
  python3 -B "$trial" run --dir "$work" --arm "$arm" --binary target/release/instinct
done
python3 -B "$trial" score --dir "$work"
```
