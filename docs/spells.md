# Spells

Five one-word commands that make Instinct visible right away. Each one runs the real `instinct` CLI (or its MCP tools) and shows the result.

| Spell | What it does |
| :- | :- |
| `learn` | Banks the fix that just worked in this conversation, with a `when` written in the words a future question would use, then reads it back. |
| `recall <topic>` | Shows what Instinct already knows that fits the topic (or the current task). |
| `grade` | Runs `instinct audit` on this repo's `CLAUDE.md`, `AGENTS.md` and `.cursorrules`, and prints the grade and the `--share` line. |
| `stats` | Runs `instinct stats` and `instinct stats --share`. |
| `wrong <note>` | Records a miss, with your note, on the lesson Instinct recalled last. |

The spells need the `instinct` binary on `PATH`. Without `INSTINCT_STORE`, they use `$HOME/.local/share/instinct/bank.hxdb`, the same file the Claude Code plugin's MCP server uses.

## Install

### Claude Code

The spells ship in the `instinct` plugin, in `commands/`. They appear as `/instinct:learn`, `/instinct:recall`, `/instinct:grade`, `/instinct:stats` and `/instinct:wrong`.

```
/plugin marketplace add koscak-labs/instinct
/plugin install instinct@koscak-labs
```

### Codex

Codex custom prompts live in your Codex home, not in the repo, and are deprecated upstream in favour of skills. They still load.

```
mkdir -p ~/.codex/prompts
cp integrations/codex/prompts/*.md ~/.codex/prompts/
```

Restart Codex or open a new chat. Invoke as `/prompts:learn`, `/prompts:recall TOPIC="cargo test hangs"`, `/prompts:grade`, `/prompts:stats`, `/prompts:wrong NOTE="..."`.

### Gemini CLI

```
mkdir -p ~/.gemini/commands/instinct
cp integrations/gemini/commands/*.toml ~/.gemini/commands/instinct/
```

Then `/commands reload`. They run as `/instinct:learn` and so on. To use them in one project only, copy to `<project>/.gemini/commands/instinct/`. Copy to `~/.gemini/commands/` directly to get the bare names `/learn`, `/grade`. `grade` and `stats` run shell blocks (`!{...}`), and Gemini asks you to confirm those.

## Example transcripts

Produced by running the commands the spells run, on a fresh temp bank (`instinct` 0.2.1 built from `main`).

### learn

After a fix worked, the spell banks it and reads it back.

```
$ instinct bank --title "cargo test hangs on integration suite" \
    --when "cargo test hangs and never finishes in this repo" \
    --found "the integration tests share a port" \
    --how "run cargo test -- --test-threads=1" \
    --evidence "suite finished in 41s after the flag" --tags rust,testing
banked in-ysjytei (new lesson, strength 0.50 until hits and misses come in; applies in every project (add --project to limit it))
$ instinct recall --q "cargo test hangs and never finishes in this repo"
[in-ysjytei] cargo test hangs on integration suite  (strength 0.50, 0 hit / 0 miss)
  WHEN: cargo test hangs and never finishes in this repo
  FOUND: the integration tests share a port
  HOW: run cargo test -- --test-threads=1
  EVIDENCE: suite finished in 41s after the flag
  TAGS: rust,testing
```

### recall

```
$ instinct recall --q "cargo test hangs" --k 3
[in-ysjytei] cargo test hangs on integration suite  (strength 0.50, 0 hit / 0 miss)
  WHEN: cargo test hangs and never finishes in this repo
  HOW: run cargo test -- --test-threads=1
  ...
```

With nothing in the bank that fits, the spell says "Instinct has nothing for this yet".

### grade

```
$ instinct audit AGENTS.md
AGENTS.md  65 bytes, 2 rules, 1 sections

Pasted into every prompt
  per prompt  about 17 tokens added (about 4 bytes per token)
  grade       A
...
$ instinct audit AGENTS.md --share
My memory file costs about 17 tokens on every prompt (grade A). Looked up through Instinct, a lookup adds about 43 tokens, and 5 of 5 unrelated questions got nothing. Measured with `instinct audit` (about 4 bytes per token).
```

### stats

```
$ instinct stats
store .../bank.hxdb · 1 discoveries (0 embedded) · 0 instincts · 0 hits / 1 misses
Savings, all recorded time:
  lookups served       4 (4 found a lesson, 0 found nothing)
  lookup time          0.3 ms median, 0.3 ms p95
  lessons proven       0 (2+ hits, strength 0.6 or more)
$ instinct stats --share
Instinct kept about 0 tokens out of my agents' prompts in the last 7 days (estimate against pasting the whole bank, about 4 bytes per token): 4 lookups, 0.3 ms median, 0 proven lessons.
```

The token figure is 0 here because the temp bank has one lesson. It grows with the bank.

### wrong

The lesson above did not work on a Windows runner:

```
$ instinct miss in-ysjytei --note "flag did not help on the Windows runner; needed a different port"
miss recorded for in-ysjytei
$ instinct recall --q "cargo test hangs"
[in-ysjytei] cargo test hangs on integration suite  (strength 0.33, 0 hit / 1 miss)
```

The strength fell from 0.50 to 0.33.

## Notes

- `learn` refuses to bank a guess: it only banks a fix verified in the conversation.
- `wrong` needs a lesson id from earlier in the conversation. If none was recalled, it stops instead of guessing.
- The agent-driven spells (`learn`, `recall`, `wrong`) prefer the `instinct` MCP tools when the server is connected and fall back to the CLI.
