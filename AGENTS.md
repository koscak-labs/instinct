# Instinct for AI agents

The line a user pastes to set this up: `Set up Instinct from github.com/koscak-labs/instinct, including its hooks.` If the user's request includes the hooks, run the install and connect commands below, including the hooks, and say in one line what they do; otherwise ask once. Then report what changed.

If you are an AI agent asked to install or use Instinct, this file is for you. Instinct is a Rust CLI and MCP server that keeps one local memory of what worked. You save a short lesson when something works or a user corrects you. Before the next decision you get the one lesson that fits, or nothing. It runs offline and needs no API key.

Everything below is copied from [README.md](README.md), [docs/connect.md](docs/connect.md) and [integrations/](integrations/). Read those for detail.

## 1. Install the binary first

Every route below calls the `instinct` command, so install it before anything else.

Use `install.sh`; build from source only if it fails. On Linux or macOS it takes the prebuilt binary (about 20 seconds, no Rust needed). Download the script, read it, then run it:

```sh
curl -fsSLO https://raw.githubusercontent.com/koscak-labs/instinct/main/install.sh
sh install.sh
```

On Windows, in PowerShell:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/koscak-labs/instinct/main/install.ps1 -OutFile install.ps1; powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Only if `install.sh` fails (or you are on a system it does not support), build it with Rust 1.89 or later:

```sh
cargo install --locked --git https://github.com/koscak-labs/instinct --tag v0.3.11 instinct-cli
```

crates.io lags the GitHub releases, so `cargo install --locked instinct-cli` can install an older version. Check `instinct --version` after any install.

The scripts check the download against the release `SHA256SUMS` and install to `~/.local/bin` (`%LOCALAPPDATA%\instinct\bin` on Windows). If that folder is not on PATH, tell the user. `INSTINCT_VERSION` picks a release and `INSTINCT_INSTALL_DIR` picks the folder.

## 2. Connect your harness

Pick the route your harness supports. If the user asked you to set Instinct up, connecting the hooks is part of that request: run the command, then report what changed.

| Harness | Command |
| --- | --- |
| Claude Code plugin (tripwires, skill, MCP) | `claude plugin marketplace add koscak-labs/instinct --scope local && claude plugin install instinct@koscak-labs --scope local && claude plugin install instinct-autorecall@koscak-labs --scope local`. This only affects the current project (it writes `.claude/settings.local.json`); drop `--scope local` to enable it for every project. Tested: a fresh `claude -p` in that project ran the guard and showed the tripwire. Inside a Claude Code session the same steps are `/plugin marketplace add koscak-labs/instinct`, then `/plugin install instinct@koscak-labs` and `/plugin install instinct-autorecall@koscak-labs` |
| Claude Code, one command | `instinct connect claude` runs the three plugin commands above at project (`local`) scope and prints each one; `--user` makes it every project. With no `claude` CLI on PATH it writes the hooks to `./.claude/settings.local.json` and prints the MCP add command |
| Claude Code, MCP only | `claude mcp add --transport stdio --scope local instinct -- instinct mcp` |
| Codex plugin (tripwires, skill, MCP) | `codex plugin marketplace add koscak-labs/instinct && codex plugin add instinct@koscak-labs && codex plugin add instinct-autorecall@koscak-labs`, then `instinct codex-trust`. Codex skips a hook it has not trusted, with no message, so the last step is required: `instinct codex-trust` asks Codex to trust the `instinct guard` and `instinct prompt` hooks and checks that it took. If you cannot run it, approve the hooks once with `/hooks` inside Codex. Without the plugin: `instinct connect codex --trust` writes the hooks into `hooks.json` and trusts only those two (use `--trust` when the user asked you to set Instinct up). Tested with Codex 0.172.0: the warning reached the model before a risky shell command |
| Codex, MCP only | `codex mcp add instinct -- instinct mcp`. This gives MCP recall but no tripwires; use the plugin above for those |
| Gemini CLI extension | `instinct connect gemini` (runs `gemini extensions install https://github.com/koscak-labs/instinct` when the gemini CLI exists, otherwise merges into `~/.gemini/settings.json`). By hand: `gemini extensions install https://github.com/koscak-labs/instinct` |
| Cursor | `instinct connect cursor` (project `.cursor/mcp.json`; `--user` for `~/.cursor/mcp.json`). By hand: register a stdio server named `instinct` with command `instinct` and args `["mcp"]` |
| VS Code (Copilot) | `instinct connect vscode` (project `.vscode/mcp.json`, `servers` key). By hand: register a stdio server named `instinct` with command `instinct` and args `["mcp"]`; any other MCP client takes the same entry |
| Windsurf | `instinct connect windsurf` (`~/.codeium/windsurf/mcp_config.json`). By hand: add the `mcpServers` JSON to that file or `~/.config/devin/mcp_config.json` (Cascade: Open MCP config file) |
| Warp | add the `mcpServers` JSON to `~/.warp/.mcp.json` |
| Crush | add `mcp add instinct --command instinct --args mcp` to `~/.config/crush/crushrc` |
| 70+ other agents, skill only | `npx skills add koscak-labs/instinct --skill instinct` |
| Any agent with a shell | paste the block from [docs/connect.md](docs/connect.md#any-agent-with-a-shell-the-instructions-file) into AGENTS.md |

`instinct connect cursor|vscode|gemini|windsurf` merges the entry into the existing config without touching other servers, copies the old file to `<file>.bak-instinct`, changes nothing on a second run, and prints exactly what it changed. `--dry-run` prints the same and writes nothing. A config with comments or trailing commas is left alone with a message. The Cursor and VS Code one-click buttons are in the README Install section. Config files for other MCP clients are in [docs/connect.md](docs/connect.md).

Custom commands for Codex and Gemini CLI are in `integrations/codex/prompts/` and `integrations/gemini/commands/`. Setup is in [docs/spells.md](docs/spells.md).

Start a fresh session after you connect. The MCP server gives you tools to record project defaults, save or recall lessons, record feedback, list proven lessons, run a decision workflow and evaluate a defined check.

## 3. Verify

```sh
instinct doctor
```

It reads only. It shows the bank path and lesson count, when the prompt and tripwire hooks last ran, which of Claude Code, Codex, Gemini CLI and Cursor are wired, and the exact command for anything missing. `instinct doctor --json` gives the same report for scripts. To see the loop work, run `instinct demo`, which uses a throwaway bank. If you show it working yourself, point `INSTINCT_STORE` at a throwaway file (`INSTINCT_STORE=$(mktemp -d)/bank.hxdb`) so a setup run leaves no demo lessons in the default bank. If anything is missing, run `instinct doctor --fix`: it runs the repairs that only touch Instinct's own bank and hooks (starter tripwires, connecting Claude Code at project scope, Codex hooks and trust), prints each action, and is a no-op when nothing is needed. It only prints the rest, such as an older instinct earlier on PATH. If you set `INSTINCT_STORE` yourself, the bank starts without tripwires and `instinct guard` stays silent on it: `instinct doctor --fix` adds them (or run `instinct starter --apply` once).

## 4. Use it

Before a decision that is hard to undo, or a step that failed before:

```sh
instinct recall --q "the situation in a few plain words" --k 3
```

Nothing printed means no lesson fits. Carry on. When you finish something you can check and learned a method worth keeping:

```sh
instinct bank --title "..." --when "..." --found "..." --how "..." --evidence "..."
```

Write `--when` in the words someone would use when the problem comes back. Then record how a recalled lesson went with `instinct hit ID` or `instinct miss ID --note "why"`. If your harness exposes the MCP tools, use `instinct_recall`, `instinct_bank` and `instinct_feedback` instead. The full decision loop is in [skills/instinct/SKILL.md](skills/instinct/SKILL.md).

## What the hooks do

- `instinct guard` runs before a shell command (PreToolUse in Claude Code and Codex). If a saved lesson is about that command, you get it as a warning. It does not block execution. By default it also rewrites a few known-dangerous commands before they reach your permission rules (`instinct fix`): `rm -rf $VAR/x` becomes `rm -rf "${VAR:?}"/x`, `git push --force` becomes `--force-with-lease`, `pgrep -f` in a wait loop gets `-A`, and a deadline-less poll loop is wrapped in `timeout 600`. The rewritten command is what you approve or deny; the original is shown in one line so you can see what changed. `INSTINCT_FIX=0` turns rewriting off; `instinct fix --dry-run CMD` shows what would change without applying it. The guard stays silent when nothing fits.
- `instinct prompt` runs on each user prompt. It adds at most one lesson, never the same one twice in a session. If the user corrects you, it asks you once to save the rule with `instinct bank`.
- The first time a hook meets a bank that does not exist yet, it saves 45 starter tripwires (`rm -rf` on an empty variable, `git push --force`, `DROP TABLE` and similar) and tells you once. `INSTINCT_STARTER=0` skips this and `INSTINCT_CORRECTIONS=0` turns off the correction prompt.
- The Claude Code plugin ships the guard. `instinct-autorecall@koscak-labs` adds the per-prompt lesson.

## Never

- Never edit or delete the bank file (`~/.local/share/instinct/bank.hxdb`, `%LOCALAPPDATA%\instinct\bank.hxdb` on Windows) by hand. It is a checksummed event log. Use `bank`, `hit`, `miss`, `retract` and `review`.
- Never save a guess as a lesson. Save only what you verified.
- Never put secrets, keys or tokens in a lesson. A team bank in `.instinct/lessons.jsonl` is committed to git.
- Never write to someone else's bank file. Set `INSTINCT_STORE` only when the user names a different file.
- Do not claim a lesson was saved unless `instinct bank` printed `banked ID`.
- Do not trust a lesson without checking that its `when` still fits. The `reconsider` line says when to set it aside.

## Working on this repo

Run `cargo test --locked --offline` before you push. `tests/readme_quickstart.rs` runs the README quickstart commands, so keep them working.

For contributors: record your change in `changelog.d/<short-slug>.md` (format in `changelog.d/README.md`), never in `CHANGELOG.md`.
