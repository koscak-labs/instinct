# Command speed: learn how long agent commands take, warn before slow foreground runs

Anything over 30 seconds in the foreground is overkill when Instinct's own lookups take microseconds. Instinct times the Bash commands your agent runs, learns what each kind usually costs on this machine, warns before a slow one starts in the foreground, and reports where the time goes.

## Wiring

The plugin's `hooks/hooks.json` carries all three hooks. By hand (Claude Code `settings.json`):

```json
{
  "hooks": {
    "PreToolUse":         [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "instinct guard" }] }],
    "PostToolUse":        [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "instinct timing" }] }],
    "PostToolUseFailure": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "instinct timing" }] }]
  }
}
```

`instinct guard` (the tripwire hook you may already have) notes when each Bash call starts. `instinct timing` closes it and records the duration. `instinct doctor` prints a `timing` line saying whether it is on.

## What it does

1. **Track.** Each PreToolUse is paired with its PostToolUse by Claude Code's `tool_use_id` (without one: session id plus the command text, hashed). The duration, whether it failed, and whether it ran in the background are folded into a per-class aggregate. Background calls return at once, so they are counted and never timed.
2. **Predict.** Before a call runs, `instinct guard` looks up its class. If the class has at least 3 foreground runs on file, a median over 30 s, and this call is in the foreground, it adds one advisory line, for example: `Instinct timing: 'cargo test' usually takes 1m35s here (p50 of 14 runs). Run it in the background, or narrow it (e.g. 'cargo test --test NAME').` This line never blocks and never rewrites the command, and stays silent below the threshold or the sample minimum.
3. **Report.** `instinct speed [--json] [--limit N]` lists the classes by total time: runs, p50, p95, total, how many ran over 30 s in the foreground, and a faster route for each slow class (full test suite to one test target; `gh run watch` to `gh pr merge --auto` or `gh pr checks --required --watch`; a foreground build to a background run).
4. **Optimise.** When a slow class has a lesson whose HOW gives a faster route (the lesson's situation, title or tags name the program, and its HOW mentions a background run, a narrower target, or the like), `instinct speed` prints the lesson id next to it. `instinct hit ID` or `instinct miss ID` then records whether the route worked, through the ordinary outcome machinery. There is no other storage.

## What is stored (the meter's promise, kept)

`<store>.timing` sits next to the bank, mode 600, one line per command class:
class, foreground runs, background runs, failed runs, foreground runs over 30 s, total milliseconds, last-seen time, and a sparse histogram of 48 log buckets (each bucket spans a factor of 1.41, so p50 and p95 are within about 20%). At most 256 classes (the least recently seen is dropped) and about 60 KB.

A line of several commands is classed by its slowest part (`cd X && sed ... && cargo test` is a `cargo test`; a trailing `+` marks more than one slow part). A polling loop (`until`/`while`/`for` with `sleep`, `pgrep` or `gh`) is its own class, `wait ci` (it mentions `gh`) or `wait poll`, with the routes "push, dispatch, report and end / `gh pr merge --auto --merge`" and "`run_in_background`, or save the PID and wait for it".

Each foreground run also adds the 1-minute load average at its start to the class (a run count over the core count and a sum), so the report and the advisory can say "the machine was busy for 3 of 4 of these runs" and a slow median is not read as a slow command.

A class is the program, its subcommand for known multi-command tools, and the names (never values) of a fixed allow-list of flags that change run time. Examples: `cargo test`, `cargo test --test`, `gh run watch`, `npm run build`, `git push`. A trailing `+arg` marks a test run narrowed by name, a trailing `+` marks a line that chains several commands. Never stored: the command line, arguments, paths, environment values, output, URLs, lesson text. A script or path program is stored as `<script>`; anything unrecognised as `<other>`.

`<store>.timing-open` holds calls that have started and not finished: a one-way hash of the call id, the start time, and a background flag. Entries older than an hour are dropped. Deleting either file loses only the measurements. A write that races another hook can lose one sample; nothing else.

`INSTINCT_TIMING=0` stops every write and the advisory. `instinct speed` still reads what is on file.

## Day-one history

`instinct speed --import [--days 30]` reads the Claude Code and Codex transcripts already on this machine, pairs each shell call with its result, and folds the durations into the same file, so the advisory works before three live runs. It keeps only the class and the duration, and it is safe to repeat: `<store>.timing-import` records how far each transcript was read. The first guard call runs it once automatically (at most 2 s per call, carrying on at the next call).
