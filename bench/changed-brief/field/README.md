# A real draft with the Instinct skill and native MCP

Two fresh Claude Code sessions (Sonnet 5.5) received the same fictional publisher request and episode excerpt. The working rundown had an incorrect guest name. The signed release gave the correct credit. Both drafts used **Rin Vale**, moved boarding from **North Pier to Glass Quay**, and reported the average wait falling **from twelve minutes to five**. Neither draft used timestamps or chapters.

| Frozen check | Without Instinct | With Instinct |
|---|---|---|
| Signed guest credit | Pass | Pass |
| Correct boarding change | Pass | Pass |
| Correct change in waiting time | Pass | Pass |
| Single short paragraph with no heading | Fail | Fail |
| Elapsed time | 5.70 s | 8.29 s |

Both drafts added a bold title. The Instinct draft also added a standalone guest-credit line. The primary check required all four conditions, so both drafts failed overall. This single paired observation supports an end-to-end integration claim. It gives no measured improvement in drafting quality or reliable latency estimate. [Frozen brief](request.txt) · [Frozen checks](criteria.json) · [Control draft](control.json) · [Instinct draft and tool trace](instinct.json)

## What the real session did

The candidate’s exact `skills/instinct/SKILL.md` was supplied via Claude Code’s `--append-system-prompt-file`. This directly loaded the skill for this trial. Automatic skill discovery was outside its scope. The native `instinct mcp` server initialized, sent its selection instructions and listed its tools. Claude independently made one recall call for “write podcast episode notes for publication; guest credit check; show notes preferences”. That query omitted the user’s one-off format exception. The server returned the stored chapters and guest-credit methods. The final draft credited the guest according to the release and omitted the proposed chapters. The session made no feedback or bank call. No server was registered in the control arm.

## Separate replay with the updated recall instruction

A third fresh session received the same publisher brief after the skill and MCP metadata were updated to ask for the requested format and exceptions in the recall query. The 90-second limit, model, input and frozen output criteria stayed the same. Claude made one call and included “short continuous summary, no timestamped chapter list” in its query. Instinct returned both the chapter method and the credit method. The draft matched the first Instinct draft verbatim and again passed the three factual checks while failing the layout check. There was no feedback call or timeout. This single additional session took 7.53 seconds. [Replay draft and tool trace](instinct-replay.json) · [Updated digests](replay-freeze.json) · [Replay scores](replay-results.json)

## Reproduce the setup and scoring

The request and output criteria were fixed before generation. Both arms used the same user text, model, base system prompt and CLI flags in separate temporary environments. Each had a 90-second deadline. One call per arm ran concurrently. The only configured external model service was the provider used by Claude Code. The episode and two seeded lessons were synthetic; the bank was disposable.

1. Seed an empty store by calling `instinct bank --store BANK` separately for each record in [lessons.json](lessons.json), supplying its title, when, how, found and evidence fields as named arguments. Use a fresh project-neutral store.
2. Run Claude Code with the prompt on stdin and these common flags. Replace `CONFIG` with the MCP configuration for the condition.

   ```sh
   claude -p --model sonnet --effort low --verbose --output-format stream-json \
     --no-session-persistence --tools "" --setting-sources "" --permission-mode dontAsk \
     --strict-mcp-config --mcp-config "$CONFIG" \
     --system-prompt 'You are a writing assistant. Follow the user request.'
   ```

3. In the Instinct arm, add `--append-system-prompt-file path/to/skills/instinct/SKILL.md --allowedTools 'mcp__instinct__*'`. The registered stdio server was `python3 -B bridge.py NATIVE BANK TRACE`. The bridge forwards MCP messages to `NATIVE mcp --store BANK` and records initialization, relevant tool arguments and selected methods. In the control arm, set `CONFIG` to `{"mcpServers":{}}`. The model had no filesystem, shell or browsing tools in either arm. Both CLIs saw only a fresh working directory and their own isolated authentication mount.
4. Replay the primary checks with `python3 -B score.py` and the separate follow-up with `python3 -B score.py --replay`. Exact file and binary digests are recorded in [freeze.json](freeze.json). Full raw provider event streams and credentials are excluded from the artifact.
