# Connect Instinct to your agent

Instinct is one command, `instinct`, and one bank file. Any agent that can run that command, or talk to an MCP server, can use it. Install the command first (see the [README](../README.md#install)), then pick the first route your agent supports:

The bank is created on first use at `$XDG_DATA_HOME/instinct/bank.hxdb`, else `~/.local/share/instinct/bank.hxdb` (`%LOCALAPPDATA%\instinct\bank.hxdb` on Windows). `INSTINCT_STORE` is optional: set it only to use another file. The `INSTINCT_STORE` entries in the config snippets below are that override; leave them out to use the default.

1. **Plugin.** Claude Code installs the skill and the MCP server in two commands.
2. **Skill folder.** `npx skills add koscak-labs/instinct --skill instinct` installs the skill into [79 agents](https://github.com/vercel-labs/skills/blob/main/docs/agents.md). The skill runs `instinct` for the agent, so the command must be on its PATH.
3. **MCP server.** `instinct mcp` speaks MCP over stdio and gives the agent tools to record project defaults, save or recall lessons, record feedback, list proven lessons, run a decision workflow and evaluate a defined check.
4. **Instructions file.** Paste the snippet at the end of this page into `AGENTS.md` or your agent's own rules file. This works with any agent that can run shell commands.

Each entry below says whether we tested it on Linux on 2026-12-01 or took it from the agent's own documentation. If something here is out of date, or your agent is missing, [open a "Connect another agent" issue](https://github.com/koscak-labs/instinct/issues/new?template=connect-agent.yml) with the config that worked.

Desktop apps started from a dock or menu often do not see your shell's PATH. If an app cannot find `instinct`, put the full path from `which instinct` in `command`.

Check your setup: `instinct doctor`

For Cursor, VS Code, Gemini CLI and Windsurf, one command writes the config below for you: `instinct connect cursor` (project `.cursor/mcp.json`, or `--user`), `instinct connect vscode` (`.vscode/mcp.json`), `instinct connect gemini`, `instinct connect windsurf`. It merges into the existing file without losing other servers, copies the old file to `<file>.bak-instinct`, changes nothing on a second run, and `--dry-run` shows the change without writing it.

## At a glance

| Agent | MCP | Skill folder | Automatic lookup on each prompt | Status |
| --- | --- | --- | --- | --- |
| Claude Code | plugin or `claude mcp add` | `.claude/skills/` | `UserPromptSubmit` hook | tested here |
| Codex CLI | `codex mcp add` | `.agents/skills/` | `UserPromptSubmit` hook from the autorecall plugin, once trusted | tested here (Codex 0.172.0) |
| OpenCode | `opencode.json` | `.opencode/skills/`, `.agents/skills/` | plugins only | tested here |
| GitHub Copilot CLI | `~/.copilot/mcp-config.json` | `.github/skills/`, `.agents/skills/` | | config tested here |
| VS Code with Copilot | `.mcp.json` or `.vscode/mcp.json` | `.github/skills/`, `.agents/skills/` | | from docs |
| Cursor | `.cursor/mcp.json` | via `npx skills` | | from docs |
| Gemini CLI | `~/.gemini/settings.json` | `.gemini/skills/`, `.agents/skills/` | `BeforeAgent` hook | from docs |
| Qwen Code | `~/.qwen/settings.json` | `.qwen/skills/` | `UserPromptSubmit` hook | from docs |
| Cline | MCP settings file | via `npx skills` | [UserPromptSubmit](#cline-automatic-recall) | hook tested in VS Code on Linux |
| Roo Code | `.roo/mcp.json` | via `npx skills` | | from docs |
| Kilo Code | `kilo.jsonc` | via `npx skills` | | from docs |
| Continue | `.continue/mcpServers/` | via `npx skills` | | from docs |
| Zed | `settings.json` | via `npx skills` | | from docs |
| JetBrains Junie | `.junie/mcp/mcp.json` | via `npx skills` | | from docs |
| Kiro | `.kiro/settings/mcp.json` | `.kiro/skills/`, `.agents/skills/` | | from docs |
| Claude Desktop | `claude_desktop_config.json` | | | from docs |
| Goose | `~/.config/goose/config.yaml` | via `npx skills` | | from docs |
| Amp | `amp.mcpServers` in settings | `.agents/skills/` | | from docs |
| Factory Droid | `droid mcp add` | `.agents/skills/` | | from docs |
| Windsurf | `~/.codeium/windsurf/mcp_config.json` or `~/.config/devin/mcp_config.json` | via `npx skills` | | from docs |
| Warp | `~/.warp/.mcp.json` | via `npx skills` | | from docs |
| Crush | `mcp add` in a `crushrc` | via `npx skills` | | from docs |
| Aider | | | | instructions file |

In every snippet, replace `/home/you/.local/share/instinct/bank.hxdb` with your bank path.

## Claude Code

Tested here. Install the plugin from a shell:

```sh
claude plugin marketplace add koscak-labs/instinct
claude plugin install instinct@koscak-labs
```

Inside a session the same steps are `/plugin marketplace add koscak-labs/instinct` and `/plugin install instinct@koscak-labs`. Add `claude plugin install instinct-autorecall@koscak-labs` (or `/plugin install instinct-autorecall@koscak-labs`) to look up a lesson on every prompt. Without the plugin, register the server yourself:

```sh
claude mcp add --transport stdio --scope local instinct -- instinct mcp
```

For automatic lookup without the plugin, add this to `.claude/settings.local.json`:

```json
{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"instinct prompt"}]}]}}
```

## Codex CLI

Tested here: `codex mcp list` shows the server enabled.

```sh
codex mcp add instinct -- instinct mcp
```

That writes this to `~/.codex/config.toml`:

```toml
[mcp_servers.instinct]
command = "instinct"
args = ["mcp"]

[mcp_servers.instinct.env]
INSTINCT_STORE = "/home/you/.local/share/instinct/bank.hxdb"
```

For unattended Codex runs, a listed server can still require an approval the session cannot ask for. If you see `MCP tool call requires approval, but approval policy is never` and you want this agent to recall from the configured bank unattended, scope that permission to recall:

```toml
[mcp_servers.instinct.tools.instinct_recall]
approval_mode = "approve"
```

Check it with a fresh task whose answer depends on a saved convention. Look for a completed `instinct_recall` call and check the returned answer. We tested the setting with Codex CLI 0.172.0 and an isolated bank. [Cross-session test and receipts](../bench/correction-carryover/README.md)

Or install the plugin from this repo. Tested here with a fresh `CODEX_HOME` (Codex CLI 0.172.0): the plugin installs, and `codex mcp list` shows the server enabled. Codex reads the repo's `.claude-plugin/marketplace.json` as a legacy marketplace file, so no extra manifest is needed:

```sh
codex plugin marketplace add koscak-labs/instinct
codex plugin add instinct@koscak-labs
```

The MCP route gives recall and no tripwires. The plugin also registers the tripwire hook (`instinct guard` before a shell command); add `instinct-autorecall@koscak-labs` for the per-prompt lookup (`instinct prompt`).

**Trust the hooks once.** Codex runs a hook only after it is trusted, and it skips an untrusted one without printing anything: until then neither hook does anything. Trust is a hash saved in `config.toml` (`[hooks.state."<hook key>"]`, `trusted_hash`), and it is dropped when the hook's definition changes. Run:

```sh
instinct codex-trust          # trusts only the `instinct guard` and `instinct prompt` hooks Codex lists, then checks
instinct codex-trust --check  # lists them and changes nothing
```

It asks Codex itself over its app-server protocol (`hooks/list`, then `config/batchWrite`), so it works for the plugin and for a hand-written `hooks.json`, and honours `CODEX_HOME`. No plugin? `instinct connect codex` writes the two hooks into `hooks.json` (`$CODEX_HOME`, else `~/.codex`; the old file is backed up to `hooks.json.bak-instinct`), with the matcher `Bash`, and prints this trust step. Add `--trust` to record trust in the same run: use it when the user asked you to set Instinct up. It trusts only the `instinct guard` and `instinct prompt` hooks in the file it just wrote, matched by Codex's own hash, says so in its output, and never trusts any other hook. Without the flag nothing is trusted.

If you cannot run either, open Codex and approve the two hooks once with `/hooks`. `instinct doctor` reports `hooks trusted by Codex` as present or absent. We checked this with Codex CLI 0.172.0 and a fresh `CODEX_HOME`: before trust, `codex exec` never ran either hook and the model saw no warning; after it, a risky `rm -rf` on an empty variable surfaced "rm -rf on a shell variable that may be empty or unset" to the model before the command ran, and the prompt hook delivered its lesson. `codex exec --dangerously-bypass-hook-trust` also runs untrusted hooks, but it skips review for every hook on that run, so do not use it as the normal route.

Codex reads skills from `.agents/skills/` in your repo and `~/.agents/skills/` for every project, and it reads `AGENTS.md`. Its `~/.codex/hooks.json` takes the same hook shape as Claude Code, including `UserPromptSubmit` (still needs the trust step above).

## OpenCode

Tested here: `opencode mcp list` shows `✓ instinct connected` (OpenCode 1.18.35). In `opencode.json`:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "instinct": {
      "type": "local",
      "command": ["instinct", "mcp"],
      "environment": { "INSTINCT_STORE": "/home/you/.local/share/instinct/bank.hxdb" },
      "enabled": true
    }
  }
}
```

Skills go in `.opencode/skills/`, `.agents/skills/` or `~/.config/opencode/skills/`.

## GitHub Copilot CLI

Tested here: `copilot mcp list` shows the server (Copilot CLI 1.0.40). In `~/.copilot/mcp-config.json`:

```json
{
  "mcpServers": {
    "instinct": {
      "type": "local",
      "command": "instinct",
      "args": ["mcp"],
      "env": { "INSTINCT_STORE": "/home/you/.local/share/instinct/bank.hxdb" },
      "tools": ["*"]
    }
  }
}
```

Skills go in `.github/skills/`, `.agents/skills/` or `~/.copilot/skills/`. Copilot's `userPromptSubmitted` hook sends `prompt` and `cwd`, but GitHub's docs say the hook's output is ignored, so it cannot add a lesson to the prompt. Use the skill or the MCP server instead.

## VS Code with GitHub Copilot

From the [VS Code docs](https://code.visualstudio.com/docs/agents/reference/mcp-configuration), not tested here. VS Code also reads a portable `.mcp.json` at the workspace root, which uses the `mcpServers` snippet below. Newer versions prefer that file. In `.vscode/mcp.json`, note the `servers` key:

```json
{
  "servers": {
    "instinct": {
      "type": "stdio",
      "command": "instinct",
      "args": ["mcp"],
      "env": { "INSTINCT_STORE": "/home/you/.local/share/instinct/bank.hxdb" }
    }
  }
}
```

## Agents that use `mcpServers`

From each agent's docs, not tested here. These agents take the same JSON, and only the file differs.

```json
{
  "mcpServers": {
    "instinct": {
      "command": "instinct",
      "args": ["mcp"],
      "env": { "INSTINCT_STORE": "/home/you/.local/share/instinct/bank.hxdb" }
    }
  }
}
```

| Agent | File |
| --- | --- |
| Cursor | `.cursor/mcp.json` in the project, or `~/.cursor/mcp.json` |
| Gemini CLI | `.gemini/settings.json` in the project, or `~/.gemini/settings.json` |
| Qwen Code | `.qwen/settings.json` in the project, or `~/.qwen/settings.json` |
| Cline | MCP Servers, then Configure, in the Cline panel |
| Roo Code | `.roo/mcp.json` in the project |
| JetBrains Junie | `.junie/mcp/mcp.json` in the project, or `~/.junie/mcp/mcp.json` |
| Kiro | `.kiro/settings/mcp.json` in the project, or `~/.kiro/settings/mcp.json` |
| Claude Desktop | `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS), `%APPDATA%\Claude\claude_desktop_config.json` (Windows) |
| Windsurf, Warp | see [Windsurf, Warp and Crush](#windsurf-warp-and-crush) |

Gemini CLI can also install the repo as an extension. The root `gemini-extension.json` registers the MCP server, and the extension brings the skill from `skills/` and the five commands from `commands/*.toml` (copies of `integrations/gemini/commands/`). This follows the [extension reference](https://github.com/google-gemini/gemini-cli/blob/main/docs/extensions/reference.md) and has not been run in a live Gemini CLI yet:

```sh
gemini extensions install https://github.com/koscak-labs/instinct
```

Gemini CLI can also look up a lesson on every prompt with a `BeforeAgent` hook, and Qwen Code with `UserPromptSubmit`. Both send `prompt` and `cwd`. We piped Gemini's input format into `instinct prompt` and got the lesson back, but we have not yet checked how either agent passes the hook's output to the model.

## Cline automatic recall

Cline can ask Instinct for a lesson before sending your message to the model. This hook requires an Instinct build with Cline support. Run `instinct --help` and look for `--format cline` on the `prompt` line.

On Linux or macOS, enable hooks in Cline and save this as `.clinerules/hooks/UserPromptSubmit` in your workspace:

```sh
#!/bin/sh
exec instinct prompt --format cline
```

Make it executable with `chmod +x .clinerules/hooks/UserPromptSubmit`. If VS Code cannot find `instinct`, use the absolute path to the executable in the script. Keep any existing hook at that path and integrate its output before installing another one.

Instinct reads the submitted prompt, scopes recall to the workspace, and sends a matching lesson back in Cline’s `contextModification` field. Cline’s task ID keeps the same lesson from being delivered twice in one conversation. A quiet result returns `{"cancel":false}`.

Tested with the released Cline 4.1.28 extension in VS Code on Linux. A local model endpoint received a marker from a matching saved lesson. The original prompt reached the endpoint in all three runs, including the previous Instinct build and the run with the lesson scoped to another workspace. [Cline’s hook contract](https://github.com/cline/cline/blob/v4.1.28/apps/vscode/proto/cline/hooks.proto)

## Other formats

From each agent's docs, not tested here.

**Zed**, in `settings.json`:

```json
{"context_servers":{"instinct":{"command":"instinct","args":["mcp"],"env":{"INSTINCT_STORE":"/home/you/.local/share/instinct/bank.hxdb"}}}}
```

**Kilo Code**, in `kilo.jsonc` or `~/.config/kilo/kilo.jsonc`:

```json
{"mcp":{"instinct":{"type":"local","command":["instinct","mcp"],"environment":{"INSTINCT_STORE":"/home/you/.local/share/instinct/bank.hxdb"}}}}
```

**Continue**, as `.continue/mcpServers/instinct.yaml`:

```yaml
name: instinct
version: 0.0.1
schema: v1
mcpServers:
  - name: instinct
    command: instinct
    args: ["mcp"]
    env:
      INSTINCT_STORE: /home/you/.local/share/instinct/bank.hxdb
```

**Goose**, in `~/.config/goose/config.yaml`:

```yaml
extensions:
  instinct:
    type: stdio
    cmd: instinct
    args: [mcp]
    envs:
      INSTINCT_STORE: /home/you/.local/share/instinct/bank.hxdb
    enabled: true
```

**Amp**, in `~/.config/amp/settings.json`. Amp only reads the `amp.mcpServers` key, and a server in a workspace file needs `amp mcp approve instinct` once:

```json
{"amp.mcpServers":{"instinct":{"command":"instinct","args":["mcp"],"env":{"INSTINCT_STORE":"/home/you/.local/share/instinct/bank.hxdb"}}}}
```

**Factory Droid**:

```sh
droid mcp add instinct "instinct mcp" --env INSTINCT_STORE=/home/you/.local/share/instinct/bank.hxdb
```

## Windsurf, Warp and Crush

Checked against each tool's official docs on 2026-12-02. None of the three was installed where this was written, so none has been run live. If you use one, a note on [issue #25](https://github.com/koscak-labs/instinct/issues/25) with what you saw is welcome. `instinct doctor` looks for an `instinct` entry in the Windsurf and Warp files below (read-only); it does not read Crush's `crushrc`, which is a shell script. Use `npx skills add` for the skill.

**Windsurf**, the same `mcpServers` JSON as above. The [Cascade MCP page](https://docs.devin.ai/windsurf/plugins/cascade/mcp) says Cascade opens `~/.config/devin/mcp_config.json` (`$XDG_CONFIG_HOME/devin/mcp_config.json` when that is set, `%AppData%/devin/mcp_config.json` on Windows), and that the editor's own MCP discovery reads `~/.codeium/windsurf/mcp_config.json` (`~/.codeium/windsurf-next/mcp_config.json` for Next). The easiest route is **Open MCP config file** in Cascade's MCP menu, which opens the right file. The same page says the file handles `${env:NAME}` in `command`, `args` and `env`, so a bank path can come from your environment. A project can also keep `.devin/mcp_config.json` (shared) or `.devin/mcp_config.local.json` (not committed), per the [Windsurf MCP page](https://docs.windsurf.com/windsurf/cascade/mcp).

```json
{
  "mcpServers": {
    "instinct": {
      "command": "instinct",
      "args": ["mcp"],
      "env": { "INSTINCT_STORE": "/home/you/.local/share/instinct/bank.hxdb" }
    }
  }
}
```

**Warp**, in `~/.warp/.mcp.json` for every project, or `.warp/.mcp.json` at a project root. The [Warp MCP docs](https://docs.warp.dev/agent-platform/capabilities/mcp) show the same `mcpServers` shape with `command`, `args` and `env`, and say configurations copied from other MCP clients can be pasted in: **Settings**, **Agents**, **MCP servers**, then **+ Add**. Warp starts its own global servers by default, and a project-scoped server needs your approval once.

```json
{
  "mcpServers": {
    "instinct": {
      "command": "instinct",
      "args": ["mcp"],
      "env": { "INSTINCT_STORE": "/home/you/.local/share/instinct/bank.hxdb" }
    }
  }
}
```

**Crush** does not take a JSON file for this. Its [README](https://github.com/charmbracelet/crush#mcps) configures servers with `mcp add` in a `crushrc`, which is Bash with Crush builtins. Put it in `./.crushrc` (project), `./crushrc`, or `~/.config/crush/crushrc` (`%USERPROFILE%\.config\crush\crushrc` on Windows), checked in that order. The README's stdio example passes `--command`, `--args` and `--env NAME value`; it calls the old JSON format deprecated.

```bash
# ~/.config/crush/crushrc
mcp add instinct --command instinct --args mcp --env INSTINCT_STORE /home/you/.local/share/instinct/bank.hxdb
```

Crush treats a `crushrc` as trusted code and runs it in a full shell, so review a project's `.crushrc` before you start Crush there.

## Tripwires

`instinct guard` reads a pre-tool hook payload and, when a saved lesson fits the command the agent is about to run, adds that lesson as a warning. The guard never blocks. By default it rewrites a few known-dangerous commands (`instinct fix`): `rm -rf $VAR/x` becomes `rm -rf "${VAR:?}"/x`, `git push --force` becomes `--force-with-lease`, `pgrep -f` in a wait loop gets `-A`, and a deadline-less poll loop is wrapped in `timeout 600`. It tells the agent what it changed in one line, and your permission rules still judge the rewritten command. `INSTINCT_FIX=0` turns rewriting off; `instinct fix --dry-run CMD` shows what would change. It prints nothing when no lesson fits, when the input is malformed, or when there is no bank yet. Tag command lessons with the tool and the command (for example `--tags 'tool_bash pkill'`) so the guard can match them.

**Claude Code.** The `instinct` plugin registers it for shell commands, so `claude plugin install instinct@koscak-labs` (or `/plugin install ...` in a session) is enough. Without the plugin, add this to `.claude/settings.local.json`:

```json
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"instinct guard"}]}]}}
```

**Codex.** Install the plugin and run `instinct codex-trust` (see [Codex CLI](#codex-cli)). Or add the hook to `~/.codex/hooks.json`, with the matcher `Bash` (Codex reports every shell call as `Bash`), and trust it the same way. Codex reads the warning from the JSON that `instinct guard` prints:

```json
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"instinct guard"}]}]}}
```

Both formats come from the [Claude Code](https://code.claude.com/docs/en/hooks) and Codex hook docs. We tested them by piping real payloads into `instinct guard`. In a live Claude Code session the plugin route works. In `codex exec` (Codex CLI 0.172.0) both the plugin and `~/.codex/hooks.json` work once the hook is trusted, and the model reads the warning before the command runs; before that, Codex skips the hook silently. Gemini CLI and Copilot CLI payloads are read, but their pre-tool hooks have no documented way to add context without blocking the call, so the guard stays silent there.

## Team memory

A team can share lessons through the repo it already shares. The project bank is a plain JSONL file at `<repo>/.instinct/lessons.jsonl`; the hooks and the MCP server read it in addition to your own bank, yours first.

```sh
instinct team init                      # creates .instinct/ with the union-merge rule and an empty bank
git add .instinct && git commit -m "Share lessons through the repo"
instinct bank --team --title '...' --when '...' --found '...' --how '...' --evidence '...'
git add .instinct && git commit && git push
```

A teammate pulls and their agents get the lesson on the next prompt or tool call. `instinct hit ID` and `instinct miss ID` on a lesson that lives in the project bank are written there, each with its own `team:` outcome key, so everyone's evidence adds up in one place. A hit on a lesson from your own bank stays in your bank.

How it holds up under git:

- `.instinct/.gitattributes` sets `lessons.jsonl merge=union`, so a merge keeps both sides' lines and does not conflict. Union merge may interleave them, so a hit can sit above its lesson; the reader sorts the lines (lessons first, then events by time) and ignores file order.
- A line that arrives twice (the same history merged again, a copy-paste) counts once.
- A line that cannot be read, such as a leftover conflict marker, is skipped with one note on stderr. A hook does not fail because of it.
- The native `bank.hxdb` journal keys every row by its byte offset, so two clones cannot merge it. That is why the project bank is JSONL. `.instinct/.gitignore` keeps the write lock and the local index snapshot (`*.lock`, `*.idx`) out of git. Lessons banked with `--team` carry no embedding vector.

The bank is found by walking up from the working folder (the `cwd` in a hook payload, else the process folder) to the nearest `.instinct/lessons.jsonl`, stopping at the git root, and never counting your home folder. `INSTINCT_TEAM=0` turns it off for reading and for `--team` writes. `instinct doctor` prints a `team` line with the file and its lesson count when it finds one. Anyone who can read the repo can read the lessons, so keep secrets out of them.

## Any agent with a shell: the instructions file

If your agent can run commands, it can use Instinct with no MCP and no plugin. Paste this into `AGENTS.md` (Codex, Amp, Crush and others read it), `CLAUDE.md`, `GEMINI.md`, `QWEN.md`, `.github/copilot-instructions.md`, or Aider's `CONVENTIONS.md` loaded with `aider --read CONVENTIONS.md`:

```markdown
## Lessons from earlier sessions (Instinct)

Before a decision that is hard to undo, or a step that has failed in this repo before, run:
`instinct recall --q "<the situation in a few plain words>" --k 3`
Read what comes back. If nothing comes back, carry on.

When you finish something you can check, and you learned a method worth keeping, save it:
`instinct bank --title "..." --when "..." --found "..." --how "..." --evidence "..."`
Write `--when` in the words someone would use when they hit the problem again.

When a recalled lesson helped, run `instinct hit ID`. When it was wrong, run `instinct miss ID --note "why"`.
```

The agent needs nothing else: the bank is at `~/.local/share/instinct/bank.hxdb` (`%LOCALAPPDATA%\instinct\bank.hxdb` on Windows). Set `INSTINCT_STORE` in the environment it runs commands in only to use a different file.
