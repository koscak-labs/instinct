# Instinct releases

## 0.2.2

**Instinct for your agent or harness.** One local memory of what worked, now with a way in for whatever agent you use and numbers that show what it saves.

- **Grade your CLAUDE.md.** `instinct audit CLAUDE.md` shows the tokens your memory file adds to every prompt and what Instinct would add instead, on an A to F scale. The same grade runs in the browser playground. `instinct import CLAUDE.md --apply` turns each rule into a lesson.
- **Tripwires.** `instinct guard` runs before a tool call in Claude Code and Codex and adds a warning when a saved lesson is about that command. It never blocks.
- **Proven lessons get trusted.** A lesson with two or more hits and a strength of 0.6 or more now tells the agent to act on it instead of re-checking its evidence.
- **See what it saved.** `instinct stats` shows lookups served, tokens kept out of prompts, lookup time and proven lessons. `--share` prints one line you can post.
- **Better recall.** Word forms are folded, so "tests", "testing" and "tested" match "test". On the 80-lesson bench recall@1 went from 32 to 34 of 40 with no new wrong lessons.
- **Install in one step.** A Claude Code plugin marketplace, the skill for 79 agents through `npx skills`, setup for about 20 MCP clients, and release builds for macOS, Windows and Linux on ARM with `cargo binstall` support.

## 0.2.1

The portable skill now opens with the decision an agent needs to make and the outcome it can learn from. The illustrated setup walks through a first decision, a lasting bank and the Claude-to-Codex badge handoff. [Install Instinct](README.md#install-instinct)

## 0.2.0

**Give your next agent the instincts your last one earned.** A lesson can now travel between agents while staying scoped to the one machine where a particular setup works. Portable methods and existing bank IDs keep working. Share the package’s exact skill with any harness using `instinct skill`.

This release also carries scoped standing instructions, rehearsal for changed briefs, faster warm offline recall, dash-prefixed CLI field values, and a verified-recovery exercise for Helix DB contributors. [Review the agent decisions](bench/standing/README.md) · [Try the recovery exercise](CONTRIBUTING.md)

## 0.1.2

The lesson studio, replay and three-round test now share the Koščák Labs visual system with the portfolio. The portable HTML downloads include their fonts, mark and styles. The new captioned clip still uses the recorded badge sheets. Agent behavior and the Helix DB file format are compatible with 0.1.1.


[Play The Instinct Test](https://koscak-labs.github.io/instinct/test/). Predict which runs finished three jobs, inspect the evidence, and send a spoiler-free invite. The downloadable `instinct-test.html` plays offline. The captioned [18-second video](https://koscak-labs.github.io/instinct/test/agent-handoff.mp4) shows the actual workshop sheets. After a comparison on your own task, you can choose to report your verdict and how the agent received its lesson.

The prompt hook now honors an explicit project name across checkouts. For example, use `instinct prompt --project lantern-studio` if another agent banked its method under that name. The default hook still uses the event directory.

Download **instinct-skill.zip** for the portable skill. Extract its `instinct/` folder into your project’s `.agents/skills/` for Codex or `.claude/skills/` for Claude Code, then start a fresh chat. The ZIP includes the skill, the architecture guide and the Apache license. Add the Linux executable for automatic retrieval across trusted tools. [Read how the bank and Helix work](skills/instinct/references/architecture.md)

Download **try-instinct.html** and open it in your browser. Pick the frustration you recognize: “I already explained this,” “It changed too much,” or “It keeps trying the same fix.” Switch between the actual Claude Code and Codex replies. Change the brief and see when the agent should set the earlier lesson aside. The situations are fictional and the runs are recorded.

Choose **Get the prompt for my AI** to begin with your very first task. If you already have a chat where a correction worked, you can also extract one lesson to take into another tool. Connected agents can bank and retrieve experiences directly. [Cross-harness replay](bench/first-use/README.md)

Choose **See the print run** to open two printable sheets from a live Claude Code to Codex handoff. Change the desk rules to see what happened when yesterday’s lesson stopped fitting. Both PDFs are inside the HTML download. [Inspect the inputs, outputs and grader](bench/relay/README.md).

**Try your own correction.** In the offline demo choose **Test a lesson on my own task**. Decide what success looks like, run the same request in two fresh chats, then compare the answers with their labels hidden. You can share just your verdict. Your criterion and pasted answers stay in the tab.

The connected engine uses native Helix DB (`.hxdb`). Every persisted outcome has a verified record. A long-running MCP session reuses an in-memory, scope-specific retrieval index. Legacy JSONL banks can be migrated and exported. [Helix DB measurements](docs/helix-showcase.md) · [Apache-2.0 license](LICENSE)

Run your first Helix DB program, change its source, or bring a failing example to the review queue. [Contributor guide](CONTRIBUTING.md)

## Try the Linux download

Download the Linux x86-64 archive and its SHA256SUMS file into an empty directory. Check the archive, extract it, then run the executable from inside the extracted folder:

```sh
sha256sum --ignore-missing --check SHA256SUMS
tar xzf instinct-linux-x86_64.tar.gz
cd instinct
./instinct demo
```

The demo needs no API key, model download, network connection, or existing Instinct setup. Its temporary store is removed when it finishes. To connect a real agent, use the included skill and [integration guide](README.md). The Linux archive includes the Cargo sources, tests and benchmark fixtures.

## What the first release demonstrates

Five experiences compete for the next decision. In a reconstructed record-merge task, fresh Codex sessions used a prior method to answer without looking up the reference. In the snapshot variant, they applied the exception and returned the newest balance. The unrelated calculation surfaced no experience.

Across 36 decisions, live retrieval and the full static bank both saved four lookups compared with the unaided arm. All answers were correct. On the longer historical replay, lexical search recovered 123 of 264 previously useful or protective recalls. Recognition across changes in wording is the outstanding research problem. [See the answers, timings and limits](bench/backtest/README.md).

A good external replication starts with a real discovery from one project. Freeze a fresh task, an independent success check and a case where following the hunch would be wrong. Share what the agent tried first, whether it worked, and which lookup or action it saved. Keep private bank entries out of published results.
