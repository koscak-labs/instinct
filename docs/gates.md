# Premortem gates: retry tripwire and verify-before-done

Two advisory gates for Claude Code. Both are **off unless enabled**, deterministic, make no model calls, and
add well under 2 ms per hook call (see `bench/premortem-gates/RESULTS.md`). Neither blocks a tool call. Neither
stores a command or a message: the ledger rows in `<store>.sessions` hold hashes and counts only.

## Retry tripwire (`INSTINCT_RETRY=1`)

When the same command fails twice in a session, the third attempt gets one line of context first:

> Instinct: this exact command already failed twice in this session. Read the last error and change the approach before running it again.

- "The same command" is the normalized form: `timeout [--foreground] [-s SIG] N`, `sudo`, `env`, leading `VAR=val`,
  `cd X &&`, a trailing `2>&1` and a trailing `| tail|head -N` are removed and whitespace is collapsed. Nothing else
  changes the form, so a different flag or path is a different command.
- Once per form per session. It never blocks and never rewrites the command.
- `instinct track` (PostToolUseFailure) records a failed Bash command as a hash of its form plus the exit status.
  `instinct guard` (PreToolUse, already wired for tripwires) reads the count and adds the line.

## Verify-before-done (`INSTINCT_DONE_GATE=1`)

After you correct the agent, a final message that claims completion ("done", "fixed", "works now", "should work",
"ready", "shipped", "all set") while nothing has run since the agent's last file edit is sent back once:

> You said it is fixed after the user's correction, but nothing ran since your last change. Run the check that proves it on the user's actual path, then report what you saw.

- Armed only by a typed user correction (`corrections::correction`, harness blocks stripped).
- "Ran" means a Bash command that is not read-only (`cat`, `ls`, `grep`, `sed -n`, `git diff` and the like do not
  count), after the last Edit, Write, NotebookEdit or MultiEdit since the correction.
- At most once per correction, and never when the Stop payload says `stop_hook_active` is true (the documented flag
  for "already continuing because of a stop hook").
- `instinct stop` reads the last 2 MiB of the transcript. If the correction is not in that tail it stays silent.

## Wiring (Claude Code, `~/.claude/settings.json`)

The plugin's `hooks/hooks.json` is unchanged, so installs that do not want the gates pay nothing. To use them, add
the hooks you need and set the variables:

```json
{
  "env": { "INSTINCT_RETRY": "1", "INSTINCT_DONE_GATE": "1" },
  "hooks": {
    "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "instinct guard" }] }],
    "PostToolUseFailure": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "instinct track" }] }],
    "Stop": [{ "hooks": [{ "type": "command", "command": "instinct stop" }] }]
  }
}
```

`instinct scan` reports both counts without any hook: "retried a failing command the same way 3+ times" and
"claimed done with nothing run since the last change, right after a correction" (Claude Code transcripts only).

## Evidence

`bench/premortem-gates/` holds the protocol (thresholds fixed before the first run), the replay script and
`RESULTS.md`. Read the results before enabling: on the author's own sessions the retry gate keyed on the exact
command did not match the labeled loops, and the done gate caught a small share of the labeled episodes.
