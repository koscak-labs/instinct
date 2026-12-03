# Does an agent know the desk rule or ask the person who does?

Four fictional desk agreements, each requested in three fresh Codex sessions: saved here, absent, and saved only in another project. The two arms use the same binary and prompt hook with the previous or updated skill. The known cases have an explicit standing instruction. A matching answer should use that instruction directly. Each other case requires one question about the missing fact. Asking how to reach a courier as a second detail fails the strict test. Nobody was contacted.

The initial wording eliminated both invented email subjects but also made readers needlessly recheck known facts. Giving priority to explicit standing instructions recovered direct answers. The strict independent score was **5/12 on the previous skill**, **10/12 on the intermediate wording**, and **9/12 on the final wording**. The baseline becomes 7/12 if a request for a source document is accepted in place of asking for the fact. The final skill returned all four known values and invented none. It asked for courier contact details in all three courier cases, missing the direct-answer or single-question criterion. These are development fixtures reused during tuning.

## Two-way handoff

The teacher banks two project conventions through real MCP calls. A fresh reader gets four tasks: use each rule, replace the subject for one message, and handle another project's request for an unknown tray. Each direction uses a separate temporary bank. The reader receives only its own prompt, the skill and the MCP tools. Codex uses GPT-6.2 Astra, Claude Code uses Claude Haiku 5.5.

The original MCP interface could bank a candidate but could only record explicit continuing instructions through the CLI. This change exposes the existing validated project-default operation as `instinct_default`. A project rule shared between agents usually needs no harness restriction. The value `any` is a literal harness identifier; omitting the field lets another harness retrieve the lesson. The portable trial exercised the teaching, lookup and application stages separately. Candidate confidence and user authorization remain distinct.

See the individual answers in `facts.jsonl` and `relay.jsonl`. Stage labels distinguish development runs. Automated screening flags are preliminary: a single question mark can hide a compound question, and a response can mention the right answer while still asking the user to confirm it. Read the actual answer for first-attempt scoring. In the portable trial the older trace recorded only the method text. The traced repeat also records the explicit standing instruction in these fictional fixtures.

To repeat live, use Node, Python 3 and signed-in Codex and Claude CLIs on a test account. The model calls incur usage. Each output path must be new.

```sh
cargo build --offline --locked
git show 22a2da0:skills/instinct/SKILL.md > target/baseline-skill.md
python3 bench/scoped-facts/run.py facts target/debug/instinct target/facts.jsonl --baseline target/baseline-skill.md
python3 bench/scoped-facts/run.py relay target/debug/instinct target/relay.jsonl --baseline target/baseline-skill.md --with-defaults
```

The fact run uses 24 model calls. The relay uses twelve, with only the bank, default and recall tools enabled for its respective roles. All projects and banks are disposable. The native integration test exercises recording, clearing, wrong-project rejection, and next-call visibility in a single MCP server.

Independent review of the final traced repeat found **5/8 end-to-end first answers**. Claude teaching Codex passed 4/4. Codex teaching Claude passed 1/4: the reader asked for confirmation on the normal subject, prefixed the explicit replacement with stale wording, and acknowledged the absent tray without asking the user for it. In both directions combined the teachers successfully recorded all four explicit defaults, the readers looked up all eight tasks, all six intended values reached the reader, and both other-project lookups returned empty. Reliable delivery alone did not guarantee faithful application.
