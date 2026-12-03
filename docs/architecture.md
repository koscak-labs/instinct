# How Instinct works

Instinct is one small binary that gives every agent you use the same memory of what worked. It learns from outcomes, finds the one lesson that fits in a fraction of a millisecond, measures whether it helped, and quiets lessons that keep failing. It has no server, no account and no third-party dependencies, and the same engine also runs in your browser.

| Part | Measured |
| --- | --- |
| Binary | 1.45 MB, Linux x86-64 release build |
| Dependencies | 0 third-party crates, std only |
| Lookup, resident MCP | 0.09 ms median at 100 lessons, 0.22 ms at 10,000 |
| Lookup, cold CLI call | 4.8 ms at 100 lessons, 19 ms at 1,000 (process start included) |
| Browser build | 161 KB WebAssembly, [try it](https://koscak-labs.github.io/instinct/playground/) |
| Storage | one checksummed, append-only `.hxdb` file per bank |
| Delivered per prompt | at most one lesson, a few hundred bytes |

Lookup times come from [the storage benchmark](helix-showcase.md#cold-and-resident-lookups) on one Linux machine with optional embeddings off.

## The loop

```mermaid
flowchart TB
    A["Your agents<br/>Claude Code · Codex · Cursor · Gemini CLI · any MCP client"]

    subgraph DOORS["Doors"]
        direction LR
        P["instinct prompt<br/>before each prompt"]
        G["instinct guard<br/>before each tool call"]
        M["instinct mcp<br/>tools and prompts"]
        S["instinct prompt, next turn<br/>asks once for a verdict"]
    end

    subgraph ENGINE["Recall engine"]
        direction LR
        E1["Scope"] --> E2["Brief"] --> E3["Rank<br/>BM25 + RRF"] --> E4["Gate<br/>2 anchor words"] --> E5["Quiet"] --> E6["Top 1"]
    end

    J[("bank.hxdb<br/>checksummed event journal")]

    subgraph SELF["Self-measurement"]
        direction LR
        MT["meter"]
        SE["sessions"]
        EV["instinct eval"]
        DR["instinct dream"]
    end

    A --> DOORS
    DOORS --> ENGINE
    J --> E1
    E6 -->|"one lesson, or nothing"| A
    A -->|"hit or miss"| J
    S -.->|"asks once for a verdict"| A
    E6 --> MT
    E6 --> SE
    MT --> EV
    SE --> EV
    J --> EV
    EV -->|"quarantine, reword, merge"| J
    DR -.-> ENGINE
```

Every arrow is a command you can run by hand. The hooks only call the same commands at the moments an agent decides: before a prompt, before a tool call, and when a session ends.

## Doors

| Moment | Command | What it does | What it never does |
| --- | --- | --- | --- |
| Before each prompt | `instinct prompt` | Reads the prompt and working folder from the hook payload and adds at most one lesson; the first time it meets a new bank it banks the 45 starter tripwires and tells you once (`INSTINCT_STARTER=0` skips it) | Never blocks the prompt: every error exits 0 |
| Before each tool call | `instinct guard` | Matches the command or file path against saved lessons and adds a tripwire note; seeds a new bank with the starter tripwires the same way | Never blocks; may rewrite a risky Bash command (`instinct fix`, off with `INSTINCT_FIX=0`) |
| Your next prompt | `instinct prompt` | If a lesson from earlier in the session has no verdict, adds one line asking the agent to record `instinct hit` or `instinct miss` if your reply shows how it went | Never asks twice in one session, never adds a turn of its own; the same door asks once per session to bank a correction when your message corrects the agent ("no, use pnpm"; `INSTINCT_CORRECTIONS=0` skips it), after any verdict question |
| Session end, optional | `instinct settle` | The same question as a Stop hook, for harnesses without a prompt hook | Never asks twice in one session |
| Any time | `instinct mcp` | MCP server over stdio with recall, bank, feedback tools, usage instructions and six prompts | Never opens a network port |
| Any time | `instinct recall`, `bank`, `hit`, `miss` | The same engine from any shell, script or agent that can run a command | |

Claude Code reads the hook output as JSON context, and Codex documents the same form. Other harnesses use MCP, the skill or the plain CLI. [docs/connect.md](connect.md) lists every route and says which ones we tested ourselves.

## Recall in six steps

Most memory tools paste everything they know into the prompt. Instinct does the opposite: it hands over one lesson, and only when the situation clearly matches.

```mermaid
sequenceDiagram
    autonumber
    participant H as Harness hook
    participant I as instinct prompt
    participant B as bank.hxdb
    participant A as Agent
    H->>I: prompt, cwd, session id
    I->>B: read and verify events
    B-->>I: lessons in scope
    I->>I: brief, rank, gate, quiet
    I-->>H: one lesson, or nothing
    H->>A: lesson as context
    A->>B: instinct hit or miss
```

1. **Scope.** A lesson can be limited to a project, persona, harness, version or machine, and can expire. Lessons outside the current scope are never ranked. This policy is authored in Helix and compiled to Rust (`src/eligibility.hlx`).
2. **Brief.** A quoted passage that the agent is asked to translate or count is data, not a request, so ranking uses the words around it. An explicit change of instructions ("this time, keep the old header") excludes lessons that would undo it (`src/brief.hlx`).
3. **Rank.** BM25 over the title, `when` line, method and tags. If you point Instinct at a local Ollama embedding model, vector similarity is fused in with reciprocal rank fusion (k = 60). The `when` line counts three times as much as the method, and stronger lessons win ties.
4. **Gate.** A lesson is eligible only when the situation shares two words of four or more letters with its title, `when` line or a tag. Words are folded first, so "warnings" matches "warning" and "updated" matches "update". This gate is why Instinct stays silent on unrelated work.
5. **Quiet.** A lesson with 2 misses and no hits, or with 3 or more misses making up at least three quarters of its outcomes, stops being delivered. It stays in the bank and can return if it earns hits.
6. **Deliver.** The top lesson is rendered with its evidence and a validity line. A lesson with 2 or more hits and strength 0.6 or more is marked "proven in use", and agents are told to act on it unless its reconsider condition applies. A lesson already delivered in this session is not sent again.

Strength is (hits + 1) / (hits + misses + 2), so a new lesson starts at 0.50. Looking a lesson up never changes its score. Only outcomes do.

## The bank

```mermaid
flowchart LR
    W["bank, hit, miss,<br/>retract, review"] -->|"append + checksum"| J[("bank.hxdb")]
    J -->|"verify and fold on read"| V["current lessons<br/>strength, state"]
    J -.->|"resident MCP index,<br/>rebuilt when the file changes"| R["0.1 ms lookups"]
    J --> X["instinct export<br/>JSON lines"]
```

- **Event-sourced.** Nothing is edited in place. Saving a lesson, recording a hit or miss, retracting an outcome and quarantining a lesson are separate events. The current state is folded from the history on read, so every number can be traced back to the event that produced it.
- **Verified.** Each record is written with an FNV-1a checksum, and every read checks keys, record boundaries and checksums. A damaged record is reported with its byte offset ("invalid Helix DB event at byte 515; restore a verified copy"), never silently used.
- **Private by default.** The file is created with mode 0600 in a 0700 directory (`~/.local/share/instinct/` or `%LOCALAPPDATA%\instinct\`). One writer at a time holds an identity lock.
- **Written in Helix.** The journal, eligibility policy, recall index and storage adapter are authored in Helix, Koščák Labs' own language, and exported to plain Rust that is checked into this repo. CI checks that every Helix source and exported file still matches its own `<file>.sha256` pin (`tools/check-pins.sh`). [How Helix fits in](helix-showcase.md). In the code this storage layer is called Helix DB; it is not related to the HelixDB graph database.

Three side files hold counts only, never lesson text: `<store>.timing` (per command class: run counts, a duration histogram, last seen; no command, path or argument; [docs/speed.md](speed.md)), `<store>.meter` (one line per lookup: bytes delivered, bytes in the whole bank, microseconds) and `<store>.sessions` (which lesson ids were delivered in which session, pruned after 35 days). Deleting either loses only the measurements.

## It measures itself

Instinct records enough to answer the question every memory tool avoids: did it help?

| Command | Answers |
| --- | --- |
| `instinct stats` | How many bytes it kept out of your prompts, versus pasting the whole bank each time, and how fast lookups were |
| `instinct eval` | Which lessons paid off, which misled, which were delivered but never judged, which never fired, which look like duplicates, and the next three actions as commands |
| `instinct audit` | What your CLAUDE.md or AGENTS.md costs per prompt, and what the same rules would cost behind a lookup |
| `instinct dream --q USUAL --changed EXCEPTION` | Whether a changed situation still pulls the old method, before an agent meets it for real |
| `instinct decide --q SITUATION` | Which lesson would be chosen and why, as JSON |

The meter is honest by construction. Tripwire checks are excluded from "kept out of prompts", because a tool call never had the whole bank in front of it. `eval` reads only, and its one write (`--apply-quarantine`) has to be asked for.

## Runs everywhere

- **Native binaries** for Linux (x86-64, arm64), macOS (Intel, Apple silicon) and Windows, built by [the release workflow](../.github/workflows/release.yml). `cargo install --locked instinct-cli` builds the same thing from source.
- **The browser.** The playground compiles the recall engine to WebAssembly with no JavaScript framework and no build step for visitors. It grades a memory file you paste in without uploading it.
- **Every harness.** Hooks for Claude Code and Codex, MCP for everything else, an Agent Skill that `npx skills add` installs into 79 agents, and spells (`/instinct:learn`, `/instinct:recall`, `/instinct:grade`) for Claude Code, Codex and Gemini CLI.

## Design rules

1. **One lesson, not a dump.** Context is the most expensive thing an agent has. Instinct spends a few hundred bytes or nothing.
2. **Silence is a feature.** Two shared anchor words or no lesson at all. A wrong lesson costs more than a missing one.
3. **Never block the user.** Hooks advise. They exit 0 on every error, and a damaged bank never stops a prompt.
4. **Outcomes, not opinions.** Only hits and misses move a lesson. Lessons that keep failing go quiet on their own.
5. **Counts, not text.** The meter and session files never store prompts or lesson text.
6. **Local first.** One file on your disk. No account, no telemetry, no network unless you point it at your own embedding model.
7. **Every claim has a test.** The full test suite and the Helix hash check run on every push, and the numbers in this file come from benchmarks in [bench/](../bench/).

## Field-tested on our own machine

Instinct grew out of a private prototype that has been running on our main workstation since early October. [The field report](field-report.md) has 57 days of its numbers: what clearly worked, what did not, and what we changed in the public tool because of it.
