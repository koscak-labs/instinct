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

## What it cannot show

The 30-day replay cannot reproduce the live effect, because it has no git state: the working directory of 55% of those
commands is gone (finished worktrees, scratch folders) and the files' state at the time of the command is not recorded.
See the pull request for the replay numbers on the commands whose directory still exists.
