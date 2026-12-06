# Instinct releases

## 0.3.13

**Agents now learn from their own recall: a feedback prompt closes the loop, and unfinished tasks carry across prompts.**

- **Feedback prompt.** A recalled lesson with fewer than 3 hits and misses tells the agent to call `instinct_feedback` after acting on it. Once the lesson is proven, the reminder disappears. This is what makes recall quality improve from real usage.
- **Prompt continuation.** `INSTINCT_CONTINUE_TASKS` appends up to 5 unfinished task subjects to the prompt hook. No extra Stop hook, no blocking, no stderr noise.

## 0.3.12

**Persistent conditions, cross-transport parity tests, and correction carry-over proof.**

- **`instinct condition propose`** stores a synthesized condition in the bank, closing the persistent lifecycle: an agent discovers which fact separates hits from misses, the proposal survives across sessions, and `check refine` validates it.
- **Recall parity test.** CLI and MCP recall return the same lesson for the same query on the same bank, and both return nothing for unrelated queries.
- **Correction carry-over tests.** A banked correction is found in a fresh recall with paraphrased words, a hit promotes to an instinct, and project scope isolates correctly. Addresses #2.

## 0.3.11

**Six new check commands, a 10-task pilot for measured trials, and the doctor tells you when to mine your own transcripts.**

- **`instinct check content`** verifies a file manifest (paths, sizes, SHA-256 hashes) against a trusted staging directory. It hashes the bytes but writes nothing, authorizes nothing, and never discloses paths outside the root. 8 CLI tests including symlink, traversal and mutation controls.
- **`instinct check synthesize`** finds which boolean fact best separates hits from misses in labelled examples. It ranks candidates by F1 score and proposes a condition when the separator is strong enough. 6 CLI tests.
- **`instinct check route`** decides whether to run a check or use plain recall, based on measured check history (passes, fails, abstains, cost) and lesson strength. The agent gets `recall_then_check`, `recall_with_advisory_check` or `recall_only`. 6 CLI tests.
- **`instinct check transform`** verifies that produced artifacts match declared invariants (format, size, hash, dimensions). All properties of all artifacts must match for pass. 6 CLI tests.
- **`instinct check pack activate`** promotes a reviewed quarantined package to activated state. It requires the exact package digest; a modified file is rejected. 2 CLI tests.
- **`instinct doctor`** now suggests `instinct learn` when the bank has only starter tripwires and no lessons from your own work yet. The JSON output gains `user_lessons`.
- **Fuzz tests** send 12 garbage inputs to all 15 check subcommands and verify none panic or crash.
- **10 frozen pilot tasks** cover the main Instinct capabilities: rm-unset-var, force-push, stale-cache, pgrep-self-match, sed-untracked, orphan-launch, build-verify, poll-no-deadline, correction-carry and scope-isolation. The pilot protocol requires 3 arms × 2 seeds = 60 runs with blind acceptance scoring.

## 0.3.10

**Lessons written in Slovak, Czech or Polish are found by inflected queries, the guard docs no longer contradict themselves, and check hints are opt-in.**

- **Slavic suffix folding.** A lesson banked as *zápis* is now found by queries using *zápisy*, *zápisov*, *zápisami* and other grammatical cases. After accent folding, common case and plural suffixes are stripped so inflected forms share a stem. English recall is unchanged on the blind holdout sets. Addresses the non-English matching part of #80.
- **Opt-in check hints.** `INSTINCT_CHECK_HINTS=1` adds a bounded advisory to prompt recall when the selected lesson has a valid attached check. The hint is read-only: it evaluates nothing, grants no authority and records no feedback. Default recall is unchanged.
- **Guard wording fix.** AGENTS.md no longer says the guard "never blocks" and then describes rewriting. It now says "does not block execution" and explains the rewrite reaches your permission rules. A fresh agent refused to connect because of the old contradiction.
- **Narrower tripwires.** The `sed -i` tripwire stays quiet when every file it edits is tracked by git and unmodified (a wrong regex is one `git restore` away). The `git branch -D` tripwire stays quiet when every branch it deletes is fully merged. Both decisions run only when that tripwire would be shown, so the hook cost for other commands is unchanged.
- **Doctor scopes.** `instinct doctor` reads every Claude Code settings layer up to the git root, so a local-scope plugin install shows as on. The demo uses a throwaway bank.
- **Consent line.** One canonical sentence in README, AGENTS.md and llms.txt tells the agent what Instinct is before it sets it up.

## 0.3.9

**`instinct scan` replays a month of your Claude Code and Codex history in about 20 seconds, `instinct doctor --fix` repairs the setup it finds broken, and the wait tripwires are in.**

- **See what Instinct would have changed.** `instinct scan` now runs the `fix` rules and every tripwire over each distinct shell command your agents ran, in one process: how many commands, which ones `fix` would have rewritten and by which rule, which tripwires would have warned, and a sample of each rewrite showing only the changed part. A real 30 days (about 89,000 commands) takes about 24 seconds on a busy machine, instead of over ten minutes with one process per command. It now also counts the shell commands that Claude Code sub-agents run, and the ones Codex runs inside its code-mode cells, which no reader saw before. `--format json` gives the same numbers for scripts. Codex runs the tripwire hook for those cells too (checked in an isolated `codex exec` run).
- **`instinct doctor --fix`.** Doctor shows what is off in your setup and `--fix` repairs what only touches Instinct itself (the starter tripwires, the Claude Code and Codex hooks); it only prints a stale `instinct` earlier on PATH, which is another program's file. It also reads Claude Code's plugin registry, so a plugin installed for one project shows as on.
- **Wait tripwires.** A `pgrep -f` loop that matches its own shell, a wait on a PID guessed with `pgrep`, and a poll loop with no deadline now warn before they run; on a blind set of 30 commands 29 were caught. `instinct doctor --waits` finds wait loops still running after their result is in, and `--leftovers` finds orphaned launches.
- **Rewrites before dangerous commands run.** `instinct fix` (0.3.8) scored 28 of 30 on a blind set with 0 wrong rewrites and left 30 of 30 safe look-alikes untouched; this release keeps that score and the orphan-launch tripwire at 29 of 30 with no false alarms.
- **Speed and leftovers.** `instinct speed` learns how long each command takes on your machine; `speed --import` seeds it from your transcripts.
- **One command to connect each tool.** `instinct connect claude|codex|cursor|vscode|gemini|windsurf`, and `codex-trust` for Codex hooks.
- **Lessons from corrections.** `instinct learn`, and an opt-in `guide experiment` that picks which example to verify next for a lesson with two observed actions.
- **More checks.** Exact rational values, directed graphs and `implies`, local packs, and `check refine`, `export-boundary`, `integrity`, `dependencies` and `observe-receipt` / `observe-replay`.
- **Also.** A signal-gate check in CI, `--help` that lists every flag of every command, and fewer flaky tests: a CLI that refuses before reading its input no longer fails a test with a broken pipe.

## 0.3.8

**An agent now gets a dangerous command fixed before it runs, and is warned about waits and launches nobody will clean up.**

- **`instinct fix` rewrites dangerous commands before they run.** `rm -rf $X/y` becomes `rm -rf "${X:?}"/y`, `git push --force` becomes `--force-with-lease`, `pgrep -f` or `pkill -f` inside a loop gets `-A`, and a bare `until`/`while ... sleep` loop gets a `timeout 600`. Claude Code receives the rewritten command and one line saying what changed and why. On by default; `INSTINCT_FIX=0` turns it off. On a blind set of 30 risky commands it rewrote 28 with 0 wrong rewrites, and left all 30 safe commands untouched.
- **Wait and launch tripwires.** The wait tripwires scored 29 of 30 on a blind set. The new orphan-launch tripwires (`nohup cmd &`, `setsid`, `disown`, `ssh -f`, a headless browser left in the background) scored 29 of 30 with 0 of 30 false alarms, and stay silent when the launch has a `timeout`, a `trap`, a `wait`/`kill` on its PID or `systemd-run`.
- **Speed and leftovers.** `instinct speed` learns how long each kind of command takes on your machine and `speed --import` seeds it from existing transcripts. `instinct doctor --leftovers` and `--waits` find what a session left behind, `doctor --fix` stops only the stale wait loops, and `doctor` flags another `instinct` on PATH that is older or newer.
- **One command to connect each tool.** `instinct connect claude|codex|cursor|vscode|gemini|windsurf` adds Instinct to that tool. It keeps your other servers and keys, backs up the old file as `<file>.bak-instinct`, changes nothing on a second run, and leaves a config with comments untouched. `instinct codex-trust` trusts only the Instinct hooks in Codex.
- **Lessons from corrections.** `instinct learn` turns a correction into a lesson.
- **More checks.** `instinct check` gains exact rational values, directed graphs with `reachable`, `implies`, local declarative packs (`check pack preview|export|import`), and three new commands: `refine`, `export-boundary` and `integrity`. All of them take caller-supplied facts, never write a bank and never authorize an action.
- **Advisory gates.** Off by default: a retry tripwire (`INSTINCT_RETRY=1`) and verify-before-done (`INSTINCT_DONE_GATE=1`). The first replay of the stricter version missed its thresholds, and `bench/premortem-gates/RESULTS.md` says so.
- **Also.** A signal-gate check in CI, `--help` text for every command, an opt-in `instinct continue-tasks` Stop-hook adapter, and a Glama listing link in the README.

## 0.3.7

**An agent can set Instinct up on its own, Codex now sees the tripwires, and lessons are found in more languages.**

- **Easier for an agent to set up.** We told fresh Claude Code and Codex agents only "set up Instinct so it works here". In 6 runs no agent turned on the hooks, 5 built from source or picked up an old crates.io copy (0.3.0), and one left a bank with no safety warnings. Now:
  - The setup page gives the one-command install first, then the Claude Code hook install that works without a screen. It installs for the current project only by default, because one agent declined to add hooks to every session.
  - The Japanese and Chinese READMEs carry the same commands in the same order as the English one, and a test fails if they drift.
  - The first paragraph on GitHub and on the crates.io page now explains the product in plain words and points to a first example.
  - crates.io and the MCP Registry now carry each release as it ships, so an agent gets a current version either way.
  - `instinct doctor` flags a bank that has none of the starter tripwires and prints the exact command to add them.
  - We have not yet re-run the setup test with the new docs.
- **Codex now shows the tripwires to the model.** Codex skips a hook it has not trusted, with no message, so `instinct guard` and `instinct prompt` never ran there. `instinct codex-trust` asks Codex to trust just those two hooks and checks that it took, and `instinct doctor` reports whether Codex trusts them. Tested with Codex CLI 0.172.0: after trusting, a risky command showed its tripwire to the model before it ran. Claude Code output is unchanged.
- **Lessons in other languages are found more often.** Accents no longer get in the way: a Slovak question typed as "zapis" now finds a lesson written as "zápis", and the other way round. On our blind set of 120 multilingual questions, lessons found went from 51 to 70, with 0 wrong lessons delivered and 0 of 66 off-topic questions answered. English results did not change on 260 test questions, and lookup time stayed at about 8 ms with 2,000 lessons. Vietnamese letters typed as one character or as a letter plus a mark now match each other too (166 letters). The gain is on test sets we wrote, covers accents only, and does not add word-ending rules for any language.
- **A default you state once comes back first.** Say "for this project, always lead customer updates with the decision" and the agent is now offered a way to save that rule before it makes a mistake. A correction is handled before a pending "did that work?" reminder. On the next matching task your recorded default appears first, with its exceptions. In a test with a fresh Codex agent on a fictional house rule, the exact first answer went from 0 of 4 to 4 of 4 on the cases where the rule was continuing, and the text sent to the agent dropped from 773 to 552 bytes. One model, one rule and two repeats, so treat it as a first signal. A one-time edit still does not become a default. Correction detection is unchanged at 79 of 100 with 0 false alarms, and the tripwires still warn on 40 of 40 dangerous commands and 0 of 40 safe ones.
- **Cline gets lessons on each prompt.** `instinct prompt --format cline` reads Cline's hook, finds the lesson for the current workspace and adds it once per Cline task. It was tested with VS Code 1.149.0 and Cline 4.1.28 on Linux: a local model received the scoped lesson and the original prompt still arrived in every run.
- **Check that a lesson reaches the next project.** `instinct probe --expect ID --q "question"` says whether a fresh lookup in the receiving project selects that lesson, and at what rank, without recording anything. A new test of one correction handed to a fresh agent (42 decisions) found:
  - Claude with no lesson got 4 of 7 first answers right, and 7 of 7 with it.
  - Codex with no lesson got 3 of 7 right first time and asked for a reference card 4 times; with the lesson it got 7 of 7 with no extra requests, using 149,048 tokens against 232,428.
  - With two projects that disagree, each fresh agent got its own project's rule, and a third project with no rule got none.
  - For unattended Codex runs the docs now show the one approval setting that lets it read your lessons.
- **A warning before a slow command.** `instinct speed` learns how long each kind of command takes on your machine, shows the slowest ones with a faster route, and the guard now says once, before a command that usually takes over 30 seconds in the foreground (after at least 3 runs), that it could run in the background or be narrowed. It never blocks anything, never fires for background runs, and keeps only the kind of command, not its text. `INSTINCT_TIMING=0` turns it off.
- **Save a default through MCP.** The new `instinct_default` tool records, or withdraws, your continuing instruction for a lesson in its project, the same as `instinct default` on the command line. The server now lists seven tools; the six existing ones are unchanged apart from a clearer `instinct_bank` description. `instinct serve` hides this write tool unless you start it with `--allow-write`.
- **Exact fractions in checks.** A check can now compare a fact written as `1/3` or `2/4` exactly, with no rounding, so `2/4` equals `1/2`. An older version rejects the new type instead of guessing.
- **Copy lessons between two banks.** `instinct sync pull --from PATH`, `sync push --to PATH` and `sync status --with PATH` bring a bank up to date with another one on the same machine or a shared folder, in either file format. It adds only what the other side lacks, checks every record first and writes nothing if one is damaged, and gives the same result when repeated or run in either order. No network.
- **`instinct serve` (prototype).** The same MCP tools over HTTP on your own machine only, for tools that cannot start a local program. It is read-only unless you start it with `--allow-write`, it needs a key file, and it refuses any address except localhost. Measured at 2,000 lessons, a lookup takes 31.9 ms (p50) over HTTP against 29.1 ms over the usual route. Not for exposure to a network.
- **Releases are now one pull request.** `tools/bump-version.sh X.Y.Z` moves every version string, a test fails if one is left behind, and merging the release pull request tags and publishes it.

Internal: one small checksum file per Helix source instead of one shared file (no more merge conflicts), a cleaner README badge row, the HTTP framing for `serve` and the diff for `sync` written in Helix.

## 0.3.6

**Check attachment now works on Windows, and Instinct can walk an agent through a decision.**

- **Windows fix: `instinct check attach`.** In 0.3.5 it refused every policy on Windows with "--root must not end with a separator", so a lesson could not get a check there. It works now, and a test that runs on every platform covers it. Checked hits are still refused on Windows.
- **Decision workflows.** `instinct guide` runs one of ten workflows: start, options, challenge, explain, rehearse, transfer, verify, retry, handoff and debrief. Three recipes chain them (`prepare`, `investigate`, `review`), and `guide run --steps` takes your own order.
  - Try it with no setup: `instinct guide review --example spreadsheet`. The 100 built-in examples are fictional and need no bank.
  - On your own task it reads your bank and writes nothing. Saving a lesson or recording a hit stays a separate step.
  - `instinct guidebook > guide.html` writes an offline field guide of the examples.
  - MCP clients get the same workflows as `instinct_guide`, a read-only tool. The server now lists six tools.
  - We have not measured whether this changes anyone's results.
- **Check detach.** `instinct check detach --lesson ID --store BANK` withdraws a check from a lesson without deleting any history. A checked hit after that is refused until you attach a check again. Older versions refuse the check file once it holds a detach, rather than ignoring it.
- **Check composition.** `instinct check compose` joins up to 16 checks into one that passes only when every part passes. If any part is missing an assumption, the result is "abstain", not a pass.
- **Windsurf, Warp and Crush.** MCP setup for all three is in `docs/connect.md`, `AGENTS.md` and the README, taken from each tool's own docs and not run live. `instinct doctor` now also reports Windsurf and Warp.
- **No Python in the repo.** The eight verification scripts that CI runs are now Node scripts. On the same inputs their output matches the old Python scripts byte for byte. Installing or using Instinct is unchanged.

## 0.3.5

**See what your agent got wrong last month, and catch more of it before it runs.**

- **`instinct scan`.** One read-only command goes through the last 30 days of your Claude Code and Codex sessions. It shows the shell commands a tripwire would have warned about, how often you corrected the agent, and what your CLAUDE.md and AGENTS.md files cost across those prompts. Nothing leaves the machine and nothing is written. `--share` prints a short summary with counts only. On our own workstation it read 1,310 sessions in under 40 seconds.
- **40 starter tripwires, up from 36.** New: wiping a whole home folder, recursive deletes on Windows (`rmdir /s /q`, `Remove-Item -Recurse -Force`), destroying cloud resources (`aws ec2 terminate-instances`, `gcloud projects delete`, `az group delete` and more), and throwing away edits with `git restore PATH`. A separate agent wrote 80 test commands without seeing the rules. The pack warned on 40 of the 40 dangerous ones (0.3.4: 7 of 40) and on 2 of the 40 safe ones. Those two false alarms were then fixed, so the later 0 of 40 is not a blind result. [bench/tripwire-holdout](bench/tripwire-holdout/README.md). `instinct starter --apply` adds the four to an existing bank, and `instinct doctor` tells you when they are missing.
- **Fewer false alarms.** A dangerous word that a reading command only prints (`grep -rn mkfs docs/`, `echo "DROP TABLE"`) no longer warns. Neither do `rm -rf $HOME/project/build`, `find . -name '*.tmp' -delete`, `rmdir /s /q .\build` or `wipefs` without `-a`.
- **Public disasters, replayed.** We replayed 25 publicly reported coding-agent disasters through the tripwires, with the case list frozen by hash first. The 0.3.4 pack warned on 10 of the 12 cases whose source quotes the command, and on none of the 25 safe look-alikes. Every source, miss and reason is listed in [bench/disasters](bench/disasters/README.md).
- **More corrections noticed.** "nope", "again?? i told you twice" and "why did you delete the tests" now count as corrections, and praise or a new task that says "no rush" still does not. On two blind sets of 100 corrections, it caught 61 → 77 and 32 → 79, with 1 and 0 false alarms per 100 other messages.
- **Lessons that prove themselves (opt-in).** `instinct check` runs a bounded check that you attach to a lesson, over facts you supply. `hit --check` records a hit only when that check passes. MCP clients get the same checks as `instinct_check`. A check-verified hit is bound to the bank where the check was attached, so a copied check file is refused.
- **Easier for agents to install.**
  - `AGENTS.md` tells an agent how to install and verify Instinct.
  - Gemini CLI: `gemini extensions install https://github.com/koscak-labs/instinct`.
  - Codex: `codex plugin marketplace add koscak-labs/instinct`.
  - Skills: `npx skills add koscak-labs/instinct`.
  - The README has one-click Cursor and VS Code buttons.

## 0.3.4

**It learns when you correct it, and it stays quiet when unsure.**

- **Learns from corrections.** When you correct your agent ("no, we use pnpm here"), Instinct asks it once to save that as a lesson, scoped to the project. Live in Claude Code, after one correction:
  - a fresh session in the same project answered `pnpm install`, with Claude's own memory deleted;
  - another project kept `npm install`.

  On 200 blind messages it flagged 61 of 100 corrections and 0 of 100 messages that were not corrections. `INSTINCT_CORRECTIONS=0` turns it off.
- **Stays quiet when unsure.** Recall now needs a clear winner before it hands over a lesson. On 80 new blind questions, wrong lessons fell from 18 to 5. Where no lesson applied, they fell from 11 to 2. The cost was 2 fewer correct answers.
- **Team memory.** `instinct team init`, then `instinct bank --team`, saves a lesson into `.instinct/lessons.jsonl` in your repo. Teammates get it after a pull, and hit and miss counts survive git merges in any order.
- **Tripwire matcher in Helix.** The matcher behaves the same and is now authored in Helix, with 0 differences across 872,000 generated cases.

## 0.3.3

**See that it works: `instinct doctor`.** One read-only command shows:
- where your bank is and how many lessons it holds;
- when the prompt and tripwire hooks last actually ran;
- for each harness on the machine (Claude Code, Codex, Gemini CLI, Cursor), whether the tripwires, the per-prompt lesson and the MCP server are set up;
- the exact command for anything missing.

It also catches the quiet trap where your hooks run an older `instinct` that comes first on your PATH. It reads config files only to look for Instinct entries and never prints what is in them. `--json` gives the same report for scripts.

- `instinct --help` now lists `--outcome-id KEY` for `hit` and `miss`, the flag that makes a retried verdict count once.

## 0.3.2

**Numbers you can trust, and tripwires with the plugin.**

- **Tripwires come with the plugin.** `/plugin install instinct@koscak-labs` now runs the tripwire hook too. It warns before risky shell commands, and the first one also adds the 36 starter tripwires. Before, the hook was only in the optional `instinct-autorecall` plugin, so most plugin users never got a warning. Autorecall now adds only the per-prompt lesson, so installing both still warns once.
- **One success counts once.** If two agents reported the same successful edit under two lessons, merging those lessons used to count it as two hits and inflate the track record. Now an identified observation counts once, and conflicting verdicts get no vote.
- **Racing hooks deliver once.** When hooks fire at the same moment, one session now gets a lesson once instead of up to 12 times, and pruning no longer drops other sessions' records. Lookups stay at about 15.9 ms with 2,000 lessons.

## 0.3.1

**Protection from the first command.** A fresh install used to stay silent until you banked a lesson or found `instinct starter --apply`. Now the first time the prompt or tool hook meets a bank that does not exist yet, it banks the 36 starter tripwires and tells you once. The next `rm -rf "$BUILD_DIR"/*`, `git push --force` or `DROP TABLE` your agent tries gets a warning.

- **You see the tripwire too.** A fired tripwire now shows one line in your terminal, "Instinct tripwire: <title> (advisory, nothing was blocked)", besides the context the agent receives, which is unchanged. Claude Code shows it; Codex documents the same `systemMessage` field (not yet checked in a live Codex session).
- **Opt out with `INSTINCT_STARTER=0`.** No seeding and no file. Existing banks are never touched, and other commands never seed.
- **Checked live.** In real Claude Code sessions with only the Instinct hooks, 3 of 3 fresh runs created the bank with 36 tripwires on the first prompt and warned on the agent's `rm -rf` on a variable. Two and eight concurrent first calls end with exactly 36 lessons.

## 0.3.0

**Instinct now tells you whether it helped.** One local memory of what worked for every agent you use, and now it also judges and measures itself, catches risky commands before they run, and works with no setup.

- **See what your bank is doing.** `instinct eval` lists the lessons that paid off, the ones that misled, the ones delivered but never judged, the ones that never fired and likely duplicates, then gives the next three actions as commands you can run.
- **It reads what happened.** `instinct outcomes` reads the Claude Code or Codex transcript after each delivered lesson and labels it helped, misled or unused, with the line of evidence. `--apply` records each verdict once. Set `INSTINCT_EXPLORE=0.1` to withhold a share of deliveries and compare.
- **The loop closes itself.** When you write again in a session, the prompt hook asks the agent once to record a hit or miss if your reply shows how the lesson went. It rides on that turn, so there is no extra turn and the answer stays the answer. No lesson is sent twice in one session, and a lesson's title now counts toward the match.
- **It learns from sessions you already had.** `instinct mine` reads past Claude Code and Codex sessions for corrections that were then confirmed and for failures that a changed command fixed. It is a dry run by default, it never mines credential or access changes, and mined lessons stay quiet until they earn a hit.
- **Trust rules you can read.** What counts as helped, misled or a duplicate now lives in one 79-line Helix unit, [src/trust.hlx](src/trust.hlx), exported to Rust and pinned by hash. Every generated line points back to the Helix line it came from.
- **Tripwires from day one.** `instinct guard` runs before each tool call in Claude Code and Codex and adds a saved lesson about that command as a warning. It never blocks. `instinct starter --apply` gives a new bank 36 of them for the classic agent disasters: `rm -rf` on an empty variable, `git push --force`, `git reset --hard` over uncommitted work, `DROP TABLE`, `DELETE` without `WHERE`, `terraform destroy`, `curl | sh` and more. In the tests every one fires on the dangerous command (90 of 90) and stays silent on the safe neighbour and on everyday commands (274 of 274). On our own machine, tripwires cut killed shells from 8.4 a day to 0.3.
- **Fast on every prompt.** A verified index snapshot, written in Helix, makes the hooks about ten times faster: the prompt hook answers in about 12 ms instead of 118 ms at 2,000 lessons, with byte-identical answers. It rebuilds itself whenever the bank changes.
- **Grade your CLAUDE.md.** `instinct audit` shows what your memory file costs on every prompt and what Instinct would add instead, on an A to F scale, and `instinct import` turns its rules into lessons. The same grade runs [in your browser](https://koscak-labs.github.io/instinct/playground/).
- **Works with no setup.** The bank defaults to `~/.local/share/instinct/bank.hxdb` (`%LOCALAPPDATA%\instinct` on Windows). The MCP server explains itself to any client and serves six prompts. Spells such as `/instinct:learn` and `/instinct:grade` come with the Claude Code plugin, Codex and Gemini CLI, and the plugin runs on Windows.
- **A skill that triggers.** The rewritten agent skill passes 18 of 21 behaviour checks on fresh agents, up from 3.
- **Better recall.** Synonym groups for everyday developer words (rollback and revert, RAM and memory, container and pod) plus a check that one shared word is distinctive. On a blind holdout of paraphrased questions, correct lessons went from 4 to 9 of 20 with no more wrong ones. Word forms are folded, so "tests" and "tested" match "test", and an explicit change of brief is respected.
- **How it works, with receipts.** [docs/architecture.md](docs/architecture.md) draws the whole system with measured numbers, and [the field report](docs/field-report.md) covers 57 days of the prototype on our own workstation, including what did not work.
- **Install it anywhere.** Prebuilt binaries for macOS, Linux and Windows, `cargo binstall instinct-cli`, and a listing in the official MCP Registry.

Upgrading from 0.2: nothing to migrate. An existing `INSTINCT_STORE` keeps working, and the new side files (`.meter`, `.sessions`) hold counts and ids only.

## 0.2.1

The portable skill now opens with the decision an agent needs to make and the outcome it can learn from. The illustrated setup walks through a first decision, a lasting bank and the Claude-to-Codex badge handoff. [Install Instinct](README.md#install)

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
