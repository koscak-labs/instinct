# How big are agent memory files?

Most coding agents read a memory file on every prompt: `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.cursorrules` or `.github/copilot-instructions.md`. We measured 2,500 of them in public GitHub repositories to see what that costs.

**The median file adds about 784 tokens to every prompt. The median `CLAUDE.md` adds about 1,043.** A team sending 200 prompts a day with that `CLAUDE.md` spends about 208,000 tokens a day on it, before anyone asks a question. A third of all files are over 5 KB, and about one in seven is over 10 KB.

| File | Files | Median size | Median tokens per prompt | 90th percentile | Over 5 KB | Over 10 KB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `CLAUDE.md` | 500 | 4,172 bytes | 1,043 | 16,750 bytes | 42% | 19% |
| `AGENTS.md` | 500 | 3,573 bytes | 893 | 17,622 bytes | 38% | 19% |
| `GEMINI.md` | 500 | 3,020 bytes | 755 | 16,199 bytes | 32% | 17% |
| `copilot-instructions.md` | 500 | 3,010 bytes | 752 | 9,509 bytes | 27% | 9% |
| `.cursorrules` | 500 | 2,509 bytes | 627 | 11,834 bytes | 25% | 11% |
| All five | 2,500 | 3,135 bytes | 784 | 14,130 bytes | 33% | 15% |

The files came from 2,392 distinct repositories. The largest single file was 214,952 bytes. Full numbers, including the 75th and 99th percentiles and median rule counts, are in [summary.json](summary.json).

## What this means

A memory file is the simplest way to give an agent context, and for a handful of rules it is the right one. The cost is that every rule rides along on every prompt, whether it applies or not. Instinct hands over only the lesson that fits: at 80 lessons it adds about 249 bytes per question where the same lessons as one file add 22,957 ([bench](../flat-file/README.md)). To see what your own file costs, run `instinct audit CLAUDE.md` or [grade it in your browser](https://koscak-labs.github.io/instinct/playground/).

## Method

On 2026-12-01 (14:29 to 14:44 UTC) we used GitHub code search for each filename (`filename:CLAUDE.md`, `filename:AGENTS.md`, `filename:GEMINI.md`, `filename:.cursorrules`, and `path:.github filename:copilot-instructions.md`), up to 10 pages of 100 results, forks excluded. Code search found 934, 791, 889, 693 and 971 files respectively. We took a seeded random sample of 500 per filename, fetched each file from its default branch, and counted bytes, lines, bullet lines and headings. File contents were discarded after counting. Duplicates by repository and path were removed. Tokens are estimated at 4 bytes per token.

To reproduce, with an authenticated `gh`, `jq` and `node`:

```sh
./collect.sh claude 'filename:CLAUDE.md'        # one call per filename, writes list_claude.tsv
# sample 500 lines per list, then for each repo/path row:
./fetch1.sh claude OWNER/REPO path/to/CLAUDE.md >> rows.tsv
node summarize.js                                # writes summary.json and table.md
```

Code search allows about 10 requests a minute, and `collect.sh` waits when GitHub asks it to.

## Limits

- Code search ranks by relevance and returns at most 1,000 results per query, so this is not a random sample of all repositories.
- It covers default branches only, at one point in time.
- Not every nested memory file is loaded on every prompt, and some harnesses cache the prompt prefix, which lowers the price but not the context used.
- Size is not relevance. A long file can be well organised, and a short one can be noisy.
- 4 bytes per token is rough, especially for code and non-Latin text.
- Bullet counts are a line regex and include bullets inside code blocks.
- We publish aggregate numbers only. The per-repository list is not published.
