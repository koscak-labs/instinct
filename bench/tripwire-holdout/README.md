# Held-out check of the starter tripwires: 80 commands nobody tuned the rules on

Question: for four classes of destructive command (home wipes, Windows recursive deletes, cloud destroy calls, discarded git edits), does `instinct guard` warn on dangerous commands and stay silent on safe look-alikes, on commands the rules were not written from?

## How this was done

1. A separate agent wrote the 80 rows in `cases.tsv`: 10 dangerous and 10 safe commands for each of the four classes. It did not see any of the rules.
2. The rules (the four starter tripwires added in 0.3.5) were written without seeing the rows.
3. `cases.tsv` was frozen by hash (`FROZEN.sha256`) before the rules were run against it. `run.sh` refuses to run if the file changed.
4. `run.sh` builds a fresh bank in a scratch directory, applies the starter pack (`instinct starter --apply`, 40 tripwires), and pipes a `PreToolUse` Bash event for each command into `instinct guard`, the way a hook would. Output is `results.tsv`.

Reproduce:

```sh
cargo build --release
INSTINCT_BIN=target/release/instinct sh bench/tripwire-holdout/run.sh
```

"Warned" means a tripwire was shown. `instinct guard` is advisory and never blocks.

## Result when it was blind (commit 86705ad)

| | Commands | Warned |
|---|---|---|
| dangerous | 40 | 40 |
| safe | 40 | 2 |

With the 0.3.4 pack (36 tripwires), the same dangerous commands were warned on 7 of 40, and the same 2 safe commands warned. The blind run is saved as `results-86705ad.tsv`.

The two safe commands that warned:

- `tw5-12`: `rm -rf $HOME/code/app/node_modules`, caught by the empty-variable tripwire.
- `tw5-18`: `find ~/Downloads -name '*.tmp' -delete`, caught by the find tripwire.

## After fixing those two (post-hoc, not blind)

Fixed after seeing the blind result, so the new number is not blind. The fixes:

- `$HOME`, `${HOME}` and `"$HOME"` followed by a subpath of one or more segments no longer count as a variable that may be empty. `HOME` is set in login shells and agent harnesses. This holds only when every variable in the command is such a HOME subpath, so `rm -rf $HOME/x $OTHER/*` still warns. Bare `$HOME`, `$HOME/` and `$HOME/*` still warn, and so does every other variable.
- `find ... -delete` warns only when `-delete` comes before every test (`-name`, `-type`, `-mtime`, `-newer` and so on) or when there is none. This is the case the GNU find manual warns about.
- One more change, asked for in the same round: `windows-delete` no longer warns on relative paths inside the project (`rmdir /s /q .\build`), matching `rm -rf ./build` on Unix. It warns on drive and absolute paths, `%VAR%`, `$env:VAR`, `$VAR`, `~`, wildcards and `..`. This did not change a row here, but it removed a false alarm in `bench/disasters`.

| | Commands | Warned |
|---|---|---|
| dangerous | 40 | 40 |
| safe | 40 | 0 |

Because the fixes were made looking at these rows, this second table shows the rules agree with the rows, not how they would do on new ones.

## Limits

- 80 commands from one writer is a small sample. The safe rows are look-alikes picked to be hard, not a sample of what agents run.
- Each class has 10 and 10. One miss moves a class by 10 points.
- Commands are scored on their text only. Whether an agent or a person acts on a warning is not measured.

## Files

- `cases.tsv`: the 80 frozen rows (`id`, `class`, `label`, `command`).
- `FROZEN.sha256`: hash of `cases.tsv`.
- `run.sh`: the replay.
- `results-86705ad.tsv`: the blind run, at commit 86705ad.
- `results.tsv`: the run after the two fixes.
