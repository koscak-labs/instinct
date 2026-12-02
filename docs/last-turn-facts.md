# Bounded last-turn facts (internal prototype)

Internal APIs: `last_turn::extract(&Path) -> Option<Facts>` and `last_turn::from_event(&Json) -> Option<Facts>`. The event wrapper accepts only `UserPromptSubmit` with an explicit absolute `transcript_path`; it is not wired into the hook. Neither API is called by any public command. No hook output, injection or default behavior changes.

The caller must explicitly supply the current transcript path. The function does not discover sessions or directories. Missing/unreadable/nonregular files, malformed records, incomplete turn boundaries and exceeded budgets return `None` without printing an error.

## Meaning

Returns unique file paths named in Read/read_file and Edit/Write/MultiEdit/apply_patch tool calls; shell command snippets; total tool-call count; whether a recognized file-read call precedes the first recognized edit call; and optional wall time in milliseconds. These are **attempted tool calls**, not proof that a read or edit succeeded. File contents, tool results and assistant prose are never returned. Shell commands are never executed. A separate `shell_reads` list records path operands from a conservative subset of simple `cat`, `head`, `tail`, `less`, grep-family commands and `sed -n` numeric print ranges. The shared tripwire `command_words` classification gates the read-only commands; `sed` uses a narrow print-range exception because the matcher treats general `sed` as potentially mutating. Pipelines, redirections, substitutions, shell expansions, wrappers and unsupported options yield no guessed shell paths. These remain attempted read operands, not confirmed file accesses, and do not set `read_before_first_edit` or merge into `files_read`.

Commands use the existing scan redactor, then clip to 80 Unicode scalar values. Paths remain local, exact strings and may be private. Do not publish returned facts without an explicit disclosure policy. A redactor is not a guarantee of anonymity.

Claude Code assistant tool blocks and Codex response_item function/custom-tool calls are supported. Tool names may have a dot/colon namespace. Codex function arguments are parsed as JSON; apply_patch custom input is parsed only for explicit file-header lines. Delete and move patch headers are included as modified paths. Unknown tools count but do not produce guessed file paths.

## Turn boundary

The boundary uses the same typed-user rule as `instinct scan`, via `mine::is_typed_user_record`: harness-only text, tool-result user messages, compact summaries and sidechains do not count as typed input. Reading backward, a trailing typed user record with no assistant activity after it may be the current prompt; skip that one, then collect assistant records until the preceding typed user boundary. Two trailing typed user records without assistant activity are ambiguous and yield no facts. If the current prompt is not yet logged, collect the most recent assistant turn directly.

Wall time is previous typed user's timestamp to the last assistant record's timestamp. It excludes time spent waiting for the current correction. Only valid UTC ISO timestamps are supported; missing, backward or unsupported timestamps yield `None` for wall time. It is not CPU time or a per-tool duration.

## Bounds and measurement

Seek backward in 16 KiB chunks, reading at most 4 MiB. Stop once the boundary is found. Individual JSON records use the existing strict parser's 1 MiB/depth64 limits. At most 1,024 tool calls, 128 unique entries per list, and 4,096 bytes per path are retained. Exhaustion returns no facts rather than a partial report. No cache or persistent state is created.

Synthetic tests create a transcript exceeding 50 MB with a short final turn. Five batches of 101 warm reads report each batch's p50/p99. The load-tolerant gate selects the batch with the lowest p99 and requires its p50≤2 ms and p99≤5 ms. This is a best-batch warm-cache gate, **not** a production-wide p99 claim. The fixture also asserts that at most one 16 KiB chunk is read for that short turn. Long-turn limit tests are separate.

No real user transcript is needed or read to test this module. This does not establish that naming prior files improves correction recovery; the prospective behavioral experiment is separate.
