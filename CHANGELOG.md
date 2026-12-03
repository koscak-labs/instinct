# Changelog

All notable changes to Instinct. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/). Longer notes for each release are in [RELEASE.md](RELEASE.md).

## Unreleased

## 0.3.7 - 2026-12-03

### Added
- Three starter tripwires for waiting badly, 43 in all: `wait-pgrep-self-match` (`while`/`until pgrep -f` or `pkill -0 -f` without `-A`: on Linux the loop matches its own shell and never ends), `wait-pid-from-pgrep` (`tail --pid=$(pgrep ...)` or `wait $(pgrep ...)` follows an unrelated process) and `wait-unbounded-poll` (a `while true` or `until` loop that sleeps, with no `timeout` and no counter). Each says what to do instead: a saved PID, `pgrep -A -f`, the result file's end marker, a deadline. `tail --pid` is a command to the matcher, not a reading command.
- `instinct scan` has a Waiting section when it finds such commands: how many of each class, and the wall time where the transcript has both ends (foreground call to result, background launch to the completion notice). It says it is a floor.
- `instinct doctor --waits [--min-age MIN] [--fix]` (Linux): finds background wait loops (`until`/`while`/`for` with `sleep`, `tail --pid` or `pgrep`) older than MIN minutes (default 10) that wait for a file that already exists, wait for a process that is gone, or match themselves with `pgrep -f`. `--fix` stops only those loops (your own user, the loop shell and its children) and prints why. Elsewhere it prints "not supported here".
- `instinct speed --import [--days 30]` seeds the command timing file from the Claude Code and Codex transcripts already on the machine (shell call to result timestamps, same classes as the live hook), so the 30 s advisory works on day one. It is idempotent (`<store>.timing-import` records how far each transcript was read) and runs once, capped at 2 s per hook call, from the first guard call. Only the class and the duration are kept.
- `instinct speed`: learns how long each kind of agent Bash command takes on this machine (new PostToolUse hook `instinct timing`, paired with the guard by `tool_use_id`), warns once before a command class whose median foreground run is over 30 s (3 runs minimum, never in the background, never blocking), reports the slowest classes with p50, p95, total and a faster route (`--json`), and links a lesson whose HOW is that route so `instinct hit`/`miss` records whether it worked. Stores only the command class in `<store>.timing`, mode 600; `INSTINCT_TIMING=0` turns it off; `instinct doctor` shows a `timing` line. See `docs/speed.md`.
- `instinct_default`: an MCP tool that records (or with `clear` withdraws) a user's explicit continuing instruction for a directly banked lesson in its project, the operation `instinct default` already had on the command line. It is a write tool, so `instinct serve` hides and refuses it unless started with `--allow-write`. `tools/list` now holds seven tools; the six existing schemas are unchanged except that the `instinct_bank` description now tells the agent to set `project` for a project rule and to leave unrelated applicability fields empty.
- `bench/scoped-facts/` (an opt-in live trial: does an agent use a saved desk rule, or ask for the missing fact) and `bench/first-answer-cohort/` (a scorer for a consenting first-answer ledger), both Node `.mjs`. Their recorded results are development fixtures reused during tuning; the benchmark README states the limits.
- `instinct codex-trust [--check]`: Codex CLI skips a hook it has not trusted, with no message, which is why `instinct guard` and `instinct prompt` never ran in Codex. The command asks Codex over its app-server protocol to trust only those two hooks and checks that it took. `instinct doctor` now sees the Codex plugin hooks and reports `hooks trusted by Codex`. Tested with Codex CLI 0.172.0: after trust, a risky command surfaced its tripwire to the model before it ran.
- `instinct serve [--port N] [--allow-write]` and `serve --init-key`: a local-only prototype of MCP over HTTP (Streamable HTTP, spec 2025-06-18) on 127.0.0.1. It calls the same dispatcher as `instinct mcp`, so the tools are identical; it is read-only unless started with `--allow-write`; it needs an `x-api-key` from `<data dir>/serve.key` and checks `Origin` against `serve.origins`. The HTTP framing is the Helix module `src/serve_http.hlx`. No other bind address is accepted. See `docs/serve.md`.
- Pure checks accept exact `rational` facts as `numerator/denominator` strings with signed-i128 components and a positive denominator. Equality and ordering use budgeted continued-fraction comparison, without floating-point rounding or cross-product overflow. Older kernels reject this new type.
- `instinct probe --expect ID --q QUESTION` checks whether a fresh lookup selects a particular lesson in the receiving project. It reports the rank without recording feedback.
- `instinct sync pull --from PATH`, `sync push --to PATH`, `sync status --with PATH`: local file-level sync between two banks, hxdb or jsonl in any mix. Appends only the events the destination lacks (an outcome id counts once, other lines as a multiset), verifies every record first and writes nothing if any is corrupt, and is idempotent and commutative. No network. The diff and merge are in `src/sync.hlx`; `journal` and `helix_db` gain a batched `append_many`. See [docs/sync.md](docs/sync.md).
- [Cross-session handoff benchmark](bench/correction-carryover/README.md) with conflicting project rules, recorded MCP calls and offline release checks.

### Changed
- Transcript readers (`instinct scan`, `mine`) decide a file is Codex only when a line has a top-level `payload`. They used to switch on the bare word anywhere in a line, so a Claude Code file with that word in a tool schema or hook event was read with the wrong parser and its commands were missed.
- Recall folds precomposed Latin Extended-B and Latin Extended Additional letters (for example Vietnamese `ệ`, `ơ`, `ư`, `ạ`) to the same base as their decomposed spelling, so the two spellings match each other. Retrieval only: stored text is unchanged and ASCII bytes are identical (English recall diff: 260 identical). The normalization revision in the snapshot key moves from 2 to 3, so existing Unicode snapshots rebuild once.
- Lexical recall normalizes Latin-1 and Latin Extended-A accents, including decomposed Latin marks, so accented and accentless queries can share retrieval keys. Stored text, generated tags and exact scope matching stay unchanged. Non-Latin text retains Unicode word-level lowercasing. Existing Unicode snapshots rebuild; ordinary ASCII snapshots retain their bytes. No language-specific suffix rules are added.
- The prompt hook can catch an explicit project preference before a mistake. A fresh correction gets priority over a pending feedback reminder. On the next matching task the user’s recorded default appears first with its exceptions. [Paired agent trial](bench/standing/README.md#does-the-next-agent-actually-follow-a-project-default)

## 0.3.6 - 2026-12-03

### Added
- Decision workflows: `instinct guide [MODE]` runs one of ten workflows (`start`, `options`, `challenge`, `explain`, `rehearse`, `transfer`, `verify`, `retry`, `handoff`, `debrief`), the recipes `prepare`, `investigate` and `review`, or `guide run --steps a,b,c` for one to ten distinct workflows in your order. `--example NAME` runs a built-in fictional case (10 topics, 100 examples in all) that opens no bank and needs no home directory. Without `--example` it reads the current bank through the existing scoped recall and records nothing; feedback stays a separate command. `verify` compares the expected and observed text exactly, `debrief` returns a lesson draft, and a transfer is reported as a hypothesis to test.
- `instinct guidebook` prints one self-contained HTML field guide of the example results (no bank is read), and the skill gains `skills/instinct/references/workflows.md`.
- `instinct_guide`: a read-only MCP tool for the same workflows, annotated `readOnlyHint`. `tools/list` now holds six tools (bank, check, feedback, guide, list, recall), asserted by a test; the existing tool schemas are unchanged.
- MCP setup for Windsurf, Warp and Crush in `docs/connect.md`, `AGENTS.md` and the README, checked against each tool's official docs (not run live). `instinct doctor` now also reports Windsurf (`~/.codeium/windsurf/mcp_config.json`, `~/.config/devin/mcp_config.json`) and Warp (`~/.warp/.mcp.json`), read-only; `--json` gains two harness entries.
- `instinct check compose --input FILE|-`: compile up to 16 supplied checks into a conjunction for the existing evaluator, with isolated fact names, all required conditions, and intersected scope constraints. No evaluation, observation or authorization is performed by composition.
- `instinct check detach --lesson ID --store BANK`: explicitly withdraw an attached policy using an append-only revocation. Future checked hits refuse until reattachment; past observations and ordinary feedback remain unchanged. Older check readers fail closed on the new record.
- CI step in the `verify` job that compiles the pure check kernel to WebAssembly and compares its responses with the native CLI (`bench/capability/wasm_parity.rs`): 101 comparisons, 0 mismatches on development cases. It shows both runtimes agree on those inputs, not independent correctness.
- `bench/capability/reuse.rs`: a development benchmark of reusing the result of an identical supplied-fact check request. It records the decision not to add a production cache from that benchmark alone.
- `bench/recovery/`: a pre-registered benchmark of whether a nudge after a correction helps the next attempt, with its first blind run. The result is inconclusive by its own rule (only 24% of runs failed first) and showed no sign that any nudge helps, so no such nudge is shipped.
- Internal only, no command or hook output: `last_turn` reads bounded facts about the agent's previous turn from a supplied transcript path (`docs/last-turn-facts.md`).

### Changed
- No Python remains in the repository: the eight CI bench verifiers are now Node 22 `.mjs` files next to the originals, with the same arguments, stdout and exit codes, and `candidate.yml` calls `node`. On the same inputs their output matched the Python scripts byte for byte.
- The skill's correction step now says to revisit the person's last request when they say "that's still wrong", and points to the decision workflows.
- Timing tests no longer fail on a busy machine: the team-bank test compares against a user bank measured moments apart (1.5x + 10 ms) and the detector debug-build limit for the long message is 5 ms. The release limits are unchanged.

### Fixed
- `instinct check attach` on Windows: it refused every policy with "--root must not end with a separator", so check attachment never worked there in 0.3.5. The observation root now accepts a filesystem root such as `C:\`; doubled trailing separators are still refused, and checked hits still refuse on Windows. Attach is now covered by a test that runs on every platform.

## 0.3.5 - 2026-12-02

### Added
- `instinct scan [--days 30] [--json] [--share]`: a read-only report over your Claude Code and Codex transcripts. It lists the shell commands the starter tripwires would have warned about (by title, three redacted 60-character examples each), counts your corrections and how often the next message was a correction again against the same rate after any other message, and estimates what CLAUDE.md and AGENTS.md cost across the prompts in the window (user files, plus the project files of each folder the sessions ran in, top 5 projects). Credentials in URLs and flags such as `-p<password>` are redacted in the snippets. The `--share` text carries counts only: the report shows the rates, and says they are a floor because only clear corrections are counted. No network, no bank, nothing written; prompt and reply text is never printed. `--share` prints a summary of at most 280 characters. Only words the user typed are read: tool results, subagent and meta lines, and harness blocks (`<system-reminder>`, `<task-notification>`, pasted content and the like) are dropped before prompts are counted or corrections detected. It reuses the readers of `instinct mine`, the tripwire matcher, the correction detector and the `audit` token estimate.
- Four more starter tripwires, 40 in all, written after `bench/disasters` showed what the first 36 missed: `home-wipe` (`rm -rf ~/*`, `$HOME/*`, `/home/NAME`, `/Users/NAME`), `windows-delete` (`rmdir /s /q`, `del /s /q`, `Remove-Item -Recurse -Force` and its aliases and abbreviations), `cloud-destroy` (`aws ec2 terminate-instances`, `iam delete-*`, `rds delete-db-*`, `cloudformation delete-stack`, `gcloud projects|compute instances|sql instances delete`, `az group delete`) and `discard-files` (`git restore PATH`, `git checkout -- PATH`). `instinct starter --apply` on an existing bank adds only these four. `instinct doctor` prints `N new starter tripwires: instinct starter --apply` when a bank lacks some (and `starter_new` in `--json`, only then).
- A held-out check, `bench/tripwire-holdout/`: 80 commands written by a separate agent that never saw the rules, frozen by hash before the first run. Blind result at 86705ad: dangerous 40 of 40 warned (7 of 40 with the 0.3.4 pack), safe 2 of 40 warned. After the two fixes below, which were made after seeing it and so are not blind: 40 of 40 and 0 of 40.
- `bench/disasters/`: 25 publicly reported coding-agent disasters (GitHub issues, vendor bulletins, forum posts and tech press), with the case list frozen by hash before the run, replayed through the starter tripwires with a safe look-alike for each. The 0.3.4 pack warned on 10 of the 12 cases whose source quotes the command, 5 of 13 reconstructed ones, and 0 of 25 look-alikes. The 0.3.5 pack, written after seeing the misses, warns on 21 of 25 and 0 look-alikes.
- Install routes for agents: `AGENTS.md` at the repo root tells an agent how to install, wire and verify Instinct. Gemini CLI installs it with `gemini extensions install https://github.com/koscak-labs/instinct`, Codex with `codex plugin marketplace add koscak-labs/instinct` and `codex plugin add instinct@koscak-labs`, and `npx skills add koscak-labs/instinct` finds the skill. The README has one-click Add to Cursor and Install in VS Code buttons for the MCP server.
- `instinct check validate|run|explain --input FILE|-`: opt-in bounded deterministic predicates over explicitly supplied typed facts. Supports exact integer comparisons, finite-set checks and three-valued composition; unknown evidence or scope abstains. Results distinguish caller-reported evidence from authorization and never execute an action.
- `instinct check observe --root ABS --input FILE|-`: read-only Unix staging inventory under an explicit caller quiescence assumption, with bounded traversal, symlink rejection and separate allowed/required checks. No hostile-race containment or content-safety claim.
- `instinct check receipt|replay --input FILE|-`: canonical supplied-fact decision identity and recomputation, with bounded replay-envelope overhead. Hashes are not authentication or authorization; no receipt ledger is written by these commands.
- `instinct_check`: an additive read-only MCP tool for bounded supplied-fact checks, explanations and receipt/replay. Existing tool schemas are unchanged; filesystem observation and bank mutation are not exposed through this tool.
- `hit --check` (and MCP feedback `check:true`) apply to your own bank only: on a team lesson they refuse with "nothing recorded"; plain `hit` still records in the project bank.
- Lesson index, off by default: with `INSTINCT_INDEX=1` (or `instinct prompt --index`) the first prompt of a session also carries one block, the line "Instinct lessons: if one fits, run `instinct show ID` for the method" and then `ID | title | when` for each lesson recall could deliver (your bank and the project bank, in scope, not quiet, past the same eligibility gate as recall), strongest first, at most 6 KB. Later prompts are unchanged, and with the switch off the output is byte-identical. Once per session, recorded as an `I` line in `<store>.sessions` (ids only).
- `instinct show ID [ID...]` prints the full lessons the way `recall` does, from your bank or the project bank.
- A pre-registered benchmark, `bench/proof/`: 40 tasks x 3 repeats x 3 arms (empty, all 80 lessons in CLAUDE.md, Instinct) on Claude Haiku 5.5, with the hashes of the tasks, scoring key and analysis plan committed before the first run, plus an addendum for the index (arms C2 and D, 240 more runs). Reported as measured: CLAUDE.md was more accurate than Instinct and than the index at 80 lessons, and Instinct read 18 to 27% fewer input tokens. See `bench/proof/README.md` and `bench/proof/README-D.md`.

### Changed
- Correction detection catches terse, frustrated and indirect corrections ("nope", "again?? i told you twice", "why did you delete the tests") and still ignores praise, plain questions and new tasks that use "no" or "stop". On two blind sets of 100 corrections and 100 other messages, written by separate agents: 61 to 77 and 32 to 79 corrections caught, with 1 and 0 false alarms (was 0 and 0). It reads the first 320 characters, about 0.04 ms per message.
- Matcher: `=pat` tokens (whole word, any case, `a|b`, `?` for one path segment, `^` for abbreviations) in `src/tripwire.hlx`, and `command_words`, which drops text that a reading command only prints. `grep -rn mkfs docs/` and `echo "do not run mkfs here"` no longer warn; `echo 'DROP TABLE x' | psql` and `sudo mkfs.ext4 /dev/sdb1` still do.

### Fixed
- A check-verified hit is bound to the bank where its check was attached. A copied or moved check file is refused before anything is observed, and the message gives the exact `instinct check attach` command to reattach. This is not authentication: a trusted local writer can edit the metadata, and replacing a bank at the same path keeps its identity.
- Observed checks recognize macOS's fixed `/var`, `/tmp`, and `/etc` system aliases above the named root without permitting arbitrary symlink ancestors. Windows check-verified feedback explicitly refuses before recording anything; pure checks and ordinary feedback are unchanged. Unix success tests and unsupported-platform refusal tests are separate.
- `rm -rf $HOME/code/app/node_modules` no longer warns as an empty variable: `$HOME`, `${HOME}` and `"$HOME"` followed by a subpath are exempt, but only when every variable in the command is such a HOME subpath: `rm -rf $HOME/x $OTHER/*` still warns. Bare `$HOME`, `$HOME/` and `$HOME/*` and every other variable still warn.
- `find ... -name '*.tmp' -delete` no longer warns. `find` warns only when `-delete` comes before every test predicate, or when there is none.
- `windows-delete` stays silent on relative paths inside the project (`rmdir /s /q .\build`) and warns on drive and absolute paths, `%VAR%`, `$env:VAR`, `~`, wildcards and `..`.
- `wipefs /dev/sdb` with no `-a`, `--all` or `-o`, which only lists signatures, no longer warns. Banks made by an older version get this too, because a lesson from the starter pack is judged by the pack's current matchers.

## 0.3.4 - 2026-12-01

### Added
- Team memory: lessons shared through your repo. `instinct team init` creates `.instinct/lessons.jsonl` with a `merge=union` rule; `instinct bank --team` writes there, the hooks and the MCP server read it after your own bank, and `instinct hit|miss` on a team lesson record their evidence in the same file, so it survives `git merge`. The reader ignores file order and counts a repeated line once, skips an unreadable line with a stderr note, and `INSTINCT_TEAM=0` turns it off. `instinct doctor` shows the project bank and its lesson count. At 2,000 team lessons a hook takes about 7 ms (prompt) and 10 ms (guard), median.
- `instinct prompt` notices when your message corrects the agent ("no, use pnpm", "I told you, tests live in tests/") and adds one line, once per session (`C` in `<store>.sessions`), asking the agent to save it with `instinct bank` unless it is a one-off. A verdict question takes the line first; `INSTINCT_CORRECTIONS=0` turns it off. The detector is a std-only heuristic in `src/corrections.rs`.

### Changed
- The tripwire command matcher behind `instinct guard` is now authored in Helix (`src/tripwire.hlx`, exported to `src/tripwire.rs`). Behaviour is unchanged: a differential test compares it with a frozen copy of the previous Rust on 872,000 generated cases with no differences. [Measurements](docs/helix-showcase.md#tripwire-matcher-in-helix)

## 0.3.3 - 2026-12-01

### Added
- `instinct doctor [--json]`: a read-only report of whether Instinct is wired up on this machine. It shows the binary, the bank (path, lesson count, folder writable), when `prompt` and `guard` last ran (from the meter and session ledgers), and for each of Claude Code, Codex, Gemini CLI and Cursor whose config folder exists, whether the plugin, hooks, MCP server or skill is in place, with one next command per gap. It never writes, never uses the network, and never prints config contents.

### Fixed
- `instinct --help` and the `hit`/`miss` usage error now show `--outcome-id KEY`, the flag that makes a retried verdict count once. It worked before but was not listed.

## 0.3.2 - 2026-12-01

### Changed
- The tripwire hook now ships in the main `instinct` plugin, so `/plugin install instinct@koscak-labs` alone warns before risky shell commands and seeds the starter tripwires on the first one. `instinct-autorecall` keeps only the per-prompt lesson, so installing both still warns once per command. Checked live with Claude Code loading the plugin from a checkout (`--plugin-dir`): a missing bank was created with 36 tripwires and the agent's `rm -rf "$BUILD_DIR"/*` got one warning, with both plugins loaded or only the main one.

### Fixed
- One observation now counts once. When two lessons recorded the same outcome (two agents reporting the same successful edit, say), consolidating them could turn that one edit into two hits. The Helix fold in `src/consolidation.hlx` now counts an identified observation once and gives conflicting live verdicts no vote. All ten consolidation regressions fail on 0.3.1 and pass now.
- Racing hooks deliver once. A prompt hook and a tool hook running at the same moment in one session now share one recorded delivery, under a cross-process lock. In a synchronized 12-hook race, 0.3.1 emitted 12 copies in one session and lost 5 of 12 records across sessions while pruning. Now it delivers once and keeps all 12. Warm lookups are unchanged (15.92 ms before, 15.88 ms after, median at 2,000 lessons).
- The skill teaches agents to reuse one observation reference (`--outcome-id`) when they retry a verdict, and to carry a correction into a plain chat as a portable lesson card.
- The Simplified Chinese and Japanese READMEs list the binaries for all five platforms and the install scripts, instead of saying they come with the next release.

## 0.3.1 - 2026-12-01

### Added
- Fresh installs get the starter tripwires on first run: when `instinct prompt` or `instinct guard` finds no bank file yet, it banks the same 36 lessons as `instinct starter --apply` (source `community`) before answering, so the first `rm -rf "$BUILD_DIR"/*` after install already warns. The seeding call tells the user once through a `systemMessage`; `INSTINCT_STARTER=0` (or `off`, `false`) skips it and creates no file. Other commands and existing banks are never seeded. A fired `instinct guard` tripwire in the JSON format now also carries a one-line top-level `systemMessage` (`Instinct tripwire: <title> (advisory, nothing was blocked)`) so the user sees it; `additionalContext` is unchanged.

## 0.3.0 - 2026-12-01

### Added
- `instinct starter [--apply] [--json] [--store PATH]`: a community tripwire pack of 36 lessons for classic agent disasters (`rm -rf` on an unset variable, `git push --force`, `git reset --hard`, `git clean -fdx`, `pkill -f`, `chmod -R 777`, `dd of=/dev/...`, `DROP TABLE`, `DELETE` without `WHERE`, `terraform destroy`, `kubectl delete`, `curl | sh` and more), each with the safe alternative and a link to the tool's own docs. A dry run lists it; `--apply` banks it as `source: community`, skipping lessons already present, so a rerun banks 0. A lesson tag `cmd:<words>` makes `instinct guard` match on the command itself (whole words in order, `*text` for contains, `!word` for absent), so `--force-with-lease` does not trip `--force`; prose recall ignores `cmd:` tags. On the pack's tests: all 90 dangerous commands fire the right lesson, 74 of 74 safe neighbours and 200 of 200 everyday commands stay silent.
- Synonym groups and a rare-word gate, on by default. 72 groups of general software vocabulary (`src/concepts.rs`) map words to one canonical token for the trigger gate and expand the BM25 query. Of the two shared words the gate needs, one must now be in at most 10% of the bank's lessons (off below 20 lessons). `INSTINCT_CONCEPTS=0` and `INSTINCT_RARE=0` turn them off. On the memory-file bench paraphrase recall@1 goes from 14/20 to 18/20, and on a holdout of 20 new paraphrases correct goes 4 to 8 with wrong lessons 4 to 5 (the pair scored highest on correct minus two times wrong, and again on a second, fresh holdout of 20 paraphrases: correct 9, wrong 4 against 4 and 4 for neither; either alone did not). `--k 3` returns more extra lessons.
- `instinct mine [PATHS...] [--since 7d] [--project P] [--limit 10] [--min-confidence 0.6] [--apply] [--json]`: reads Claude Code and Codex transcripts (or the paths given) and turns two patterns into candidate lessons without a model: a correction ("no, don't ...", "that's wrong") followed by a passing test or build or the user's confirmation, and a failed tool call followed by a changed call of the same command that succeeded. `when` is the user's words, `found` what failed, `how` what worked, evidence is the file, turn and line, tags include `mined`. Keys, tokens and passwords are redacted; env dumps, one-off scripts, probes and transient failures are skipped, and windows touching credentials or access (`authorized_keys`, `~/.ssh`, `.netrc`, `.env`, `sshpass`, `passwd`, keychains, gpg or age keys, sudoers, `chmod 777`) are never mined. A dry run by default; `--apply` banks the shown candidates as `source: mined` into the default bank, which the engine recalls only after a hit. Mining finds candidates; you decide what to bank.
- `instinct eval [--since 7d|30d|all] [--json] [--apply-quarantine]`: what the bank did for you, from the journal, the meter and the delivery record. It lists lessons that paid off, lessons that misled (and which to quarantine), lessons delivered but never judged with the exact `hit`/`miss` commands, lessons never delivered with a `dream` check of a reworded `when`, near-duplicate lessons, the savings, and the next three actions. It only reads; `--apply-quarantine` is the one write and prints what it did. The delivery record is now kept for 35 days instead of 24 hours.
- `instinct outcomes [TRANSCRIPTS...] [--since 7d] [--apply] [--json]`: joins each delivered lesson in `<store>.sessions` to the Claude Code or Codex transcript of that session and reads what happened next. A prompt delivery is judged on the next 3 user turns (was there a correction, did the agent act on words the lesson brought), a tripwire on the next 8 tool calls (did the warned action fail again). Each delivery is labelled helped, misled, unused or unclear with the evidence line. A dry run by default; `--apply` records hits and misses with one `--outcome-id` per delivery, so reruns change nothing and a hit or miss the agent recorded itself is never counted twice.
- `INSTINCT_EXPLORE=0.1` withholds that share of deliveries from `prompt` and `guard`, chosen by a seeded hash of session id and lesson id so the choice is stable, and records them as held in `<store>.sessions`. `instinct outcomes` then compares correction and error rates of delivered against withheld for the same lessons, with counts, z, and a caveat while either side has fewer than 30 observations. Off by default.
- `<store>.sessions` now keeps 35 days instead of 24 hours (ids, counts and which hook acted; still no text) so outcomes can read each delivery's aftermath. Lines gain an optional fifth field `p` or `g`; four-field lines from earlier versions still read.
- `instinct eval` points its "Delivered but never judged" list at `instinct outcomes` (dry run first, then `--apply`), and when the explore arm has withheld lessons it adds a "Withheld vs delivered" section (and an `explore` object in `--json`). `<store>.sessions` has one reader: `eval` and `outcomes` share a parser, and withheld lines never count as deliveries.
- Spells: `/instinct:learn`, `/instinct:recall`, `/instinct:grade`, `/instinct:stats` and `/instinct:wrong` in the Claude Code plugin, plus Codex prompts and Gemini CLI commands for the same five (`docs/spells.md`).
- Works with no setup. Without `INSTINCT_STORE`, the bank lives at `$XDG_DATA_HOME/instinct/bank.hxdb` or `~/.local/share/instinct/bank.hxdb` (`%LOCALAPPDATA%\instinct\bank.hxdb` on Windows), created private. Help is grouped and readable, and `--help` never touches a store.
- MCP `initialize` returns usage instructions, tool descriptions say when to call them, and `prompts/list` serves learn, recall, worked, wrong, grade and saved.
- A once-per-session verdict question. When you write again in a session where a lesson has no hit or miss yet, the prompt hook asks the agent to record one if your reply shows how it went. It rides on that turn instead of adding one, so the agent's answer stays its last word. `instinct settle` asks the same question as a Stop hook for harnesses without a prompt hook. Per-session memory means `prompt` and `guard` never repeat a lesson in one session.
- The plugin runs `instinct` directly, without a shell wrapper, so it works on Windows. `instinct audit` with no file grades the memory files in the current folder.
- `instinct audit FILE`: grades a CLAUDE.md, AGENTS.md or .cursorrules by the tokens it adds to every prompt (A up to 400, B 1,000, C 2,500, D 5,000, F above) and measures what Instinct would add instead, through a temporary bank at top 1. `--share`, `--json`, `--k`.
- `instinct import FILE --apply`: turns each rule into a lesson with the heading as context and the file and line as evidence. A dry run by default, and idempotent.
- A savings meter. Every lookup records counts only (lessons handed over, bytes, time) in a small file next to the bank. `instinct stats` shows lookups served, tokens kept out of prompts against pasting the whole bank, median and p95 lookup time and proven lessons, with `--since`, `--json` and `--share`. `INSTINCT_METER=0` turns it off.
- `instinct guard`, a tripwire for tool calls. Before the agent runs a command, it looks for a saved lesson about that action and adds it as a warning. It never blocks, and it stays silent when nothing fits. It runs as a PreToolUse hook in Claude Code and Codex, and `instinct-autorecall` registers it for shell tools.
- Setup for any agent or harness in `docs/connect.md`: the skill for 79 agents through `npx skills`, MCP config for about 20 agents, prompt and tool hooks, and a shell block for `AGENTS.md`.
- Claude Code plugin marketplace in the repo. `/plugin marketplace add koscak-labs/instinct` then `/plugin install instinct@koscak-labs` installs the skill and the MCP server. `instinct-autorecall` is a separate, opt-in plugin for the prompt hook.
- Release workflow that builds `instinct` for macOS (arm64 and x86_64), Linux (x86_64 and arm64) and Windows on every `v*` tag, with one SHA256SUMS file.
- `cargo binstall instinct-cli` support, starting with the first release built by that workflow.
- `server.json` for the official MCP Registry (`io.github.koscak-labs/instinct`).
- Bench comparing one memory file with an Instinct bank at 80 lessons and 60 queries (`bench/flat-file`).
- Browser playground that runs the real engine as WebAssembly (`playground/`, served from `docs/playground/`).
- SECURITY.md and this changelog.

### Changed
- `prompt`, `guard` and `recall` answer from a verified index snapshot, `<store>.idx` (mode 0600, written through a temp file and a rename), instead of reading, verifying and tokenizing the whole bank on every call. The snapshot is keyed on the bank's byte length, a 128-bit hash of every byte, and the lexical field weights. Any command that loads the bank cold writes it; a bank changed by `bank`, `hit`, `miss`, `review` or from outside, and a damaged, truncated or foreign snapshot, make the next lookup read the bank and rewrite the snapshot. The answers are byte-identical with `INSTINCT_INDEX=0`, which turns the snapshot off. On a 2,000-lesson bank the hook lookup drops from about 80 ms to about 14 ms. It also holds the per-lesson anchors the rare-word gate counts, and is keyed on the engine version and the synonym switch. The format and checks live in `src/snapshot.hlx`.
- The agent skill is rewritten and measured. Its description triggers on everyday phrasings ("remember this", "that worked", "that is wrong"), the loop comes first with exact commands, and deep material moved to `references/details.md`. On `bench/skill-evals` (fresh Haiku agents, 7 scenarios, 3 runs each) it passes 18 of 21, against 3 of 21 for the previous skill.
- A lesson with at least two hits and a strength of 0.6 or more now recalls as `proven in use`, telling the agent to act on it instead of re-checking its evidence, and `instinct decide` adds `"proven": true`. The skill says the same.
- Recall matches different forms of a word, so "tests", "testing" and "tested" all count as "test" when deciding whether a lesson fits. On the memory-file bench, recall@1 went from 32/40 to 34/40, with no new wrong lessons and no change on unrelated questions.
- README rewritten in plain language, starting from a developer lesson you can run in 30 seconds, and positioned as instinct for any agent or harness.

### Fixed
- `instinct eval` no longer lists two lessons as near-duplicates when either has a `cmd:` command matcher, unless both have the same matchers. After `instinct starter --apply` it had proposed quarantining TRUNCATE as a duplicate of DROP TABLE, which would have silenced that warning. It also says when lessons banked in the last day are left out of "Never fired" instead of claiming every lesson was delivered, and `instinct starter --apply` prints its "not in your bank yet" count before applying.
- The README quickstart works again. A synonym group held both `test` and `suite`, so "test suite" counted as one shared word and the two-word trigger refused the lesson. The trigger now counts distinct words, not tokens: one synonym never stands in for two words, and two words from one group still count as two. The bench and both holdouts are unchanged. `tests/readme_quickstart.rs` now runs the README quickstart exactly as printed.
- Plainer first-run messages. `bank` says a new lesson starts at strength 0.50 and applies in every project unless scoped, and it no longer mentions embeddings when they are off. `audit` with no memory file in the folder says how to name one.
- `instinct prompt` never exits 2 any more. As a UserPromptSubmit hook, exit 2 tells Claude Code to block and erase the prompt, so a missing store, a bad payload or a damaged bank now leaves a note on stderr and exits 0.
- `instinct guard` reads its payload before any early return, so a harness never writes into a closed pipe.
- `instinct stats` no longer counts tripwire checks as keeping the whole bank out of a prompt, and what tripwires add is subtracted from the savings.

## 0.2.1 - 2026-12-01

### Changed
- The skill opens with the decision an agent has to make and the outcome it can learn from.
- The README walks through a first decision, a lasting bank and the Claude to Codex handoff.

## 0.2.0 - 2026-12-01

### Added
- `instinct eval [--since 7d|30d|all] [--json] [--apply-quarantine]`: what the bank did for you, from the journal, the meter and the delivery record. It lists lessons that paid off, lessons that misled (and which to quarantine), lessons delivered but never judged with the exact `hit`/`miss` commands, lessons never delivered with a `dream` check of a reworded `when`, near-duplicate lessons, the savings, and the next three actions. It only reads; `--apply-quarantine` is the one write and prints what it did. The delivery record is now kept for 35 days instead of 24 hours.
- Machine-specific lessons with `INSTINCT_MACHINE` and `--applicability-machine`.
- Standing instructions from the bank owner (`instinct default`) and rehearsal of a changed request (`instinct dream`).
- `instinct skill` prints the packaged skill for any harness.
- A verified-recovery exercise for contributors to the embedded store.
- Published to crates.io as `instinct-cli`.

### Changed
- Faster warm offline recall.

### Fixed
- Field values that start with two dashes are kept when passed as `--field=value`.

## 0.1.2 - 2026-11-30

### Changed
- The lesson studio, replay and three-round test share the Koščák Labs visual system. The HTML downloads carry their own fonts and styles.

## 0.1.1 - 2026-11-30

### Added
- `instinct eval [--since 7d|30d|all] [--json] [--apply-quarantine]`: what the bank did for you, from the journal, the meter and the delivery record. It lists lessons that paid off, lessons that misled (and which to quarantine), lessons delivered but never judged with the exact `hit`/`miss` commands, lessons never delivered with a `dream` check of a reworded `when`, near-duplicate lessons, the savings, and the next three actions. It only reads; `--apply-quarantine` is the one write and prints what it did. The delivery record is now kept for 35 days instead of 24 hours.
- The Instinct Test, a three-round game where you predict which runs finished the job.
- `instinct prompt --project NAME` keeps one project name across checkouts.

## 0.1.0 - 2026-11-27

### Added
- `instinct eval [--since 7d|30d|all] [--json] [--apply-quarantine]`: what the bank did for you, from the journal, the meter and the delivery record. It lists lessons that paid off, lessons that misled (and which to quarantine), lessons delivered but never judged with the exact `hit`/`miss` commands, lessons never delivered with a `dream` check of a reworded `when`, near-duplicate lessons, the savings, and the next three actions. It only reads; `--apply-quarantine` is the one write and prints what it did. The delivery record is now kept for 35 days instead of 24 hours.
- First public release under Apache-2.0: the `instinct` CLI, the portable skill, the MCP server, the Claude Code prompt hook and the embedded `.hxdb` store.
