# Cleanup: what agents leave behind

`instinct doctor --leftovers [--fix] [--min-age MIN] [--quiet]` (Linux, default 15 minutes) lists three kinds of leftover:

- stale wait loops (`until`/`while`/`for` with `sleep`, `tail --pid` or `pgrep`) whose file is already there, whose process is gone, or that match themselves;
- your own orphaned processes: parent is init or your systemd, no terminal, not in a systemd service, with a known shape (headless browser, `tail -f /dev/null`, `sleep`, a poll loop, a cargo test binary, a script run from /tmp or ~/.cache);
- worktrees of the current repo whose branch is merged into origin/main, that are clean and in use by no process.

Each item prints why, the class of command that made it, and what would have prevented it. The report is the point: fix the cause, not the symptom. It is report-only unless you ask for more: `--fix`, or `INSTINCT_CLEANUP=fix` for the `SessionEnd` hook of the Claude Code plugin. `INSTINCT_CLEANUP=0` turns it off; `instinct doctor` shows the state. `--fix` stops only your own processes, never systemd services, and removes a worktree only with `git worktree remove` (never forced).

For tests, `INSTINCT_LEFTOVERS_SCOPE_PIDS=1,2,3` limits every scan and every `--fix` to those pids and their children.

## Why there is no `SubagentStop` note for the lead

We tried a `SubagentStop` hook that said "teammate X finished; stop it unless it has queued work". Tested live with Claude Code: its `additionalContext` goes to the finished subagent, not to the lead, and it starts another turn in that subagent (the hook fired twice). `TeammateIdle` and `TaskCompleted` take no `additionalContext`. Stopping idle teammates has to come from the lead.
