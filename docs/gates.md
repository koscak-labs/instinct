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
- For a direct `python3 script.py input.csv` (or `python`) with simple filenames in the event workspace, the warning can stay quiet after a verified change. The two latest failures must both report the same absolute Python missing-file exception. The tracker checks that the argument is absent each time; the guard then checks that the same argument in the same workspace has become a regular file. This only removes the repeat warning. The next command still determines whether the repair worked. A symbolic link, a relative-only diagnostic or an opaque exit preserves the warning.
- Once per form per session. This line never blocks and never rewrites the command itself (the separate `instinct fix` rewrites are described in the guard docs).
- `instinct track` (PostToolUseFailure) records a failed Bash command as a hash of its form plus the exit status. Eligible missing inputs add a workspace-bound hash. The ledger contains no filename or traceback.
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

## Verify-before-done v2: did the checks touch what you will use? (`INSTINCT_DONE_GATE=2`)

Off by default and separate from v1 (`1` is v1, `2` is v2, one runs at a time). It targets a different failure: the
agent ran something, but not where you will look.

- **Targets** are collected from your typed messages in the session (newest first, at most 12): URLs and domains,
  IPv4 addresses and `host:port`, file paths, version and model strings (`v2.1`, `1.2.3`, `opus-4-6`), and the words
  phone, iphone, android, telegram, browser, public link, live, prod, production. They also come from any project
  lesson in scope whose HOW says "verify on" or "check on" (the text after the phrase). `staging` is not a target.
- **At Stop**, on a completion claim in a turn that changed something (an edit, or a Bash command that is not
  read-only): if targets exist and no tool call since the last edit mentions any of them (substring match after
  normalizing), the message goes back once:

  > You said it is done, but your checks did not touch what the user will use: `<up to 3 targets>`. Check there and report what you saw.

- Once per claim, never when `stop_hook_active` is true, silent when no target was named. Targets are read from the last
  1 MiB of the transcript, so a target named earlier than that is not seen.

The first replay of v2 missed its pre-registered bars (`bench/premortem-gates/RESULTS.md`); enable it knowing that.

## Wiring (Claude Code, `~/.claude/settings.json`)

The plugin's `hooks/hooks.json` is unchanged, so installs that do not want the gates pay nothing. To use them, add
the hooks you need and set the variables:

```jsonc
{
  "env": { "INSTINCT_RETRY": "1", "INSTINCT_DONE_GATE": "1" },  // or "2" for v2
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
