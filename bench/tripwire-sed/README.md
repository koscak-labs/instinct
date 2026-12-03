# Narrowing the `sed -i` tripwire

A replay of 65,099 real agent shell commands showed one tripwire as 52% of all warnings: "sed -i edits files in place with
no backup" (2,896 runs, a warning on one command in ten). A tripwire that fires that often is ignored. The rule is now narrowed
by where the command runs (`src/narrow.rs`): it stays quiet when every file is tracked and unmodified in git, and warns
otherwise.

## Blind set, written first

`holdout-sed1.tsv` has 80 commands (40 danger, 40 safe) with the git state each runs in (`git-clean`, `git-dirty`,
`git-untracked`, `no-repo`). It was written by a separate agent from a description of the labels only, before any narrowing
code existed, and its sha256 (`9f5de4e1946c...`) was recorded in `~/.cache/instinct-quests/blind-sets.sha256` before the
implementation started. `score.mjs` builds one fixture directory per environment, runs `instinct guard` for each row with that
directory as cwd and refuses to run if the file changed.

```sh
node bench/tripwire-sed/score.mjs target/release/instinct
```

| | warns on danger | warns on safe |
| --- | ---: | ---: |
| before (0.3.8) | 38 / 40 | 26 / 40 |
| narrowed | 38 / 40 | 1 / 40 |

The two dangerous commands that never warned are `sed -ni ...`: the tripwire's matcher does not read a bundled `-ni` as `-i`.
That gap predates this change and is unchanged. The one safe command that still warns is `bash -c "sed -i ..."`, because a
sed inside a string for another shell is not parsed.

## The 30-day replay

The replay cannot reproduce the live effect, because it has no git state: the working directory of 55% of the replayed `sed -i`
commands is gone (finished worktrees, scratch folders), and a file's state at the time of the command is not recorded. Measured
over the last 7 days of transcripts, each unique command run through `instinct guard` with its transcript cwd when that
folder still exists (and the git state it has today), before and after:

| | before | after |
| --- | ---: | ---: |
| `sed -i` runs warned, all | 1,613 | 1,167 (-28%) |
| `sed -i` runs warned, cwd still exists | 785 | 427 (-46%) |
| `git branch -D` runs warned | 172 | 156 (-9%) |

What still warns is mostly the real thing: files that are modified or untracked (agents edit files they just changed), folders
that are not repositories, and fan-out. The goal set for this change (80% fewer `sed -i` warnings, 50% fewer in total) is not
reached on the replay and cannot be without calling modified files safe. The blind set above is the measure that can be
trusted: 26 of 40 safe commands warned before, 1 of 40 after, with 38 of 40 dangerous ones still warned.
