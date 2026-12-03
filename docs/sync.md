# Bank sync (local files)

One bank shared between machines starts with one operation: copy the events a bank lacks from another bank file. This page covers the file-level step. It touches no network. A laptop and a phone-reachable server can use it today over any file transport (a synced folder, `scp`, a mounted share); a network transport can be built on top later.

```text
instinct sync pull   --from PATH   # append what this bank lacks from PATH
instinct sync push   --to PATH     # append what PATH lacks from this bank
instinct sync status --with PATH   # how many events each side lacks; writes nothing
```

`PATH` is a bank file in either format: a Helix DB journal (`.hxdb`) or JSONL. The two formats can sync with each other in both directions. The current bank is the usual one (`INSTINCT_STORE`, `--store`, or the default).

```text
$ instinct sync status --with ~/server/bank.hxdb
this bank lacks 12 event(s) from ~/server/bank.hxdb; ~/server/bank.hxdb lacks 3 from this bank; 0 conflicting outcome(s)
$ instinct sync pull --from ~/server/bank.hxdb
pulled 12 event(s) into ~/.local/share/instinct/bank.hxdb (3 already there, 15 read)
```

## What identifies an event

A journal row has no id of its own. An hxdb row is keyed by its byte offset, which differs between machines, so the offset is not an identity. Sync identifies an event by its content:

| Event | Identity |
|---|---|
| `hit` or `miss` with an `outcome_id` | the pair (lesson id, outcome id), whatever the line, time or note says |
| every other event (`discovery`, `review`, `retract`, `supersede`, `embed`, a hit or miss without an outcome id, ...) | its exact line, trimmed of surrounding whitespace |

The first rule is the one the fold already uses: a second report of the same outcome id for a lesson is ignored, so it must not be copied either. This is what makes one observed outcome count once when two machines both recorded it, even with different notes or timestamps.

Lines without an outcome id are a multiset. If the source holds a line three times and the destination once, the pull appends two copies. Repeated lines are therefore preserved but never multiplied by repeated syncs.

Limit: two machines that independently record a hit or miss without an outcome id, in the same second with the same note, produce the same line and count as one event. Pass `--outcome-id` (or a distinct note) when exactly-once counting across machines matters. Team-bank writes already generate a unique key.

## Guarantees

- **Verified before written.** Both banks are read first. An hxdb file is checked record by record (key, checksum, escaping); a JSONL file must be rows of JSON objects with a string `kind`. Any failure, in either file, rejects the whole operation and writes nothing. A torn tail is a failure.
- **Idempotent.** Pulling again adds nothing and leaves the file byte-for-byte unchanged.
- **Commutative.** After `A <- B` and `B <- A` both banks hold the same set of events, so they fold to the same strengths, hits and misses. It is the same set-of-lines rule the team bank uses.
- **Append only.** New events go through the journal's own write path (`journal::append_many`: the identity lock, the torn-tail check, one sync, and for hxdb a byte-for-byte check of each new record). History is never rewritten or reordered. See "Crash behaviour" below.
- **Concurrent writers.** `pull` holds the destination's identity lock (the one `hit`, `miss` and `bank` take) from the diff to the last append, so a writer cannot slip a duplicate in between.
- **Index snapshot.** The snapshot is keyed by the file's state, so the next read after a pull rebuilds it as it does after any bank change.

## Conflicts and order

Two machines can record opposite verdicts for the same outcome id. A bank keeps its own verdict. `status` counts these as conflicting outcomes and `pull` reports how many it kept local. Nothing is overwritten, so the two banks do not converge on that outcome until a person decides which report stands (`retract` the wrong one).

Pulled events are appended after the destination's own, in the source's order. Hits, misses and strengths do not depend on order. State events that do (`review`, `standing_instruction`, `supersede`, `retire`, and their undo events) resolve by append order, so after a sync the latest pull wins on those. Two machines that edit the same lesson's review state concurrently should settle it by hand.

An outcome that both machines recorded with the same id but a different timestamp is kept once per bank, each with its own line, so time-window meters can differ by that timestamp.

## How it is built

The diff and merge live in `src/sync.hlx` and export to `src/sync.rs` with the pinned toolchain (see the export commands in [helix-showcase.md](helix-showcase.md)); `tools/check-pins.sh` pins both files. `src/main.rs` carries only the command wiring. Batched appends were added to `src/journal.hlx` and `src/helix_db.hlx` (`append_many`), because a sync of thousands of events with one fsync each took over 20 s on a real disk. A single `append` now calls `append_many` with one event.

Measured on a 2,000 + 2,000 lesson pair (3,000 events pulled, a debug build, NVMe disk): 0.22 to 0.30 s for every combination of jsonl and hxdb.

## Crash behaviour

A batch is not atomic. `append_many` writes the new events one after another under one lock and syncs once at the end, so:

- Another reader or writer that honors the bank's lock never sees a half-written batch while the writer is alive.
- If the writer stops part-way (killed process, full disk, failed hxdb write check), the bank can hold a prefix of the batch: whole events, each with its own checksum in an hxdb file. Nothing marks the prefix as incomplete, so it reads as ordinary events. Running the same pull again adds only the missing ones (covered by `pulling_twice_adds_nothing`, not by a kill test).
- A power loss or kernel crash during the write can leave a torn final record, exactly as it can for a single `append`. An hxdb bank with a torn record is refused with "restore a verified copy". A JSONL bank gets a broken last line, which a later `sync` refuses to read. Because one sync covers the whole batch, durability after power loss is per batch, not per event as with a single append.
- JSONL events carry no checksum; only hxdb records do.

Files written this way have the same bytes as the same events appended one by one (`append_bytes_tests` in `src/main.rs` pins single-event output to what the previous release wrote), so an older binary reads them. That test compares bytes. A spot check also ran the origin/main binary (0.3.6) on a jsonl and an hxdb bank filled by `sync pull`: it read all four discoveries in both. That check was run by hand, not in CI.
