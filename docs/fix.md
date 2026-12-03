# Fixes before the command runs

`instinct guard` used to warn. Agents often ignore a warning, so a lesson can now carry a rewrite and the hook applies it.

A starter lesson lists the rewrites it owns with `fix:<rule>` tags. When the PreToolUse hook sees a Bash command it runs the rules, and if one applies it answers with the whole rewritten `tool_input` (`hookSpecificOutput.updatedInput`) and one context line:

    Instinct rewrote: <old> -> <new> (lesson <id>: <why>)

| Rule | Before | After |
|---|---|---|
| `guard-var` | `rm -rf $BUILD/out`, `rm -rf ~/$DIR`, `rm -rf "$BUILD"/out` | every unguarded variable in an `rm -rf` word becomes `"${BUILD:?}"` (inside double quotes `${BUILD:?}`); aborts if empty; `$HOME` is exempt |
| `force-lease` | `git push --force` or `-f` | `git push --force-with-lease` |
| `pgrep-A` | `until ! pgrep -f x; do sleep 1; done` | `until ! pgrep -A -f x; ...` (the loop ignores its own command line; this rule takes the loop, so `loop-timeout` does not also wrap it) |
| `loop-timeout` | a lone `until`/`while ... sleep` loop with no deadline | `timeout 600 bash -c '<loop>'` |
| `bg-slow` (opt-in, `INSTINCT_FIX_BG=1`) | a foreground Bash call in a class with p50 over 30 s (`instinct speed`) | `run_in_background: true` |

The engine is token-level and quote-aware. It edits only a word it fully understands, leaves every other byte as it was, and leaves a command alone when it cannot parse it (unbalanced quotes, backticks, heredocs, `$(...)`).

## Control

- On by default for the four safety fixes (`guard-var`, `force-lease`, `pgrep-A`, `loop-timeout`). `bg-slow` is opt-in with `INSTINCT_FIX_BG=1`: a live trial (haiku and sonnet, 3 runs each) found no wall-time gain from running a slow foreground call in the background, because the agent waits on the result anyway, and fewer tasks completed. By default the timing advisory is shown instead.
- `INSTINCT_FIX=0` turns it off. Retracting the pack lesson that owns a rule turns that rule off.
- `instinct fix --dry-run CMD` prints what would change. Nothing runs.
- `instinct doctor` shows `command fixes` on or off.

## Harnesses

Claude Code applies `updatedInput`; the hook does not return a permission decision, so your permission rules still judge the rewritten command. Codex only accepts `updatedInput` together with `permissionDecision: "allow"`, which would auto-approve the call, so on Codex the hook stays a warning that names the safe form. Gemini CLI and Copilot CLI have no documented way to add context from this hook and stay silent.
