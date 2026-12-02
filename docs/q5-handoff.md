# Q5 local handoff: lessons checked against observed artifacts

Base: `8f25a6b8fa201aa6e5fb2452be5d50c43cb65a17`. Branch: `feat/capability-check-q5`. Changes are local and uncommitted; no publication is implied.

## What works

Attach an explicit artifact policy to an existing lesson, then run `hit ID --check --root ABS --trusted-staging --outcome-id KEY`. A hidden extra or missing required file makes the check fail and records no hit. A passing observed inventory records one hit with receipt metadata in the same journal event. Retrying counts once. Ordinary claimed feedback remains unchanged.

`eval` adds a `verification` summary only when verification event markers exist. The subset is derived through the existing consolidation credit path: retractions/disputes do not receive extra credit, cross-lesson transfers and changed bindings downgrade to claimed. Verified means the supported inventory predicate passed under the explicit trusted/quiescent premise, not that the lesson caused success or the release is globally safe.

MCP feedback supports `check:true` only with server-owned `INSTINCT_CHECK_ROOT` and per-call `trusted_staging:true`; request roots cannot widen it. Existing no-check requests use the old path.

## Local verification

- Q5 acceptance: 23 passed, including forged-success refusal, retries/concurrency, scope/grants, mutation failures, migration, MCP and consolidation/retractions.
- Full current-base suite: 368 passed, 0 failed, 3 explicitly ignored. Final pinned-export rerun is recorded in the accompanying evidence manifest.
- Parent end-to-end: extra file + 'it worked' => exit 2, no hit; remove only extra => one check-verified hit; retry => already recorded; eval verified=1, claimed=0.
- No-check bank/hit/miss/recall/eval parity against pristine 8f25 binary passed (only generated wall-clock field excluded).
- WASM compilation passed. Actual live authenticated harness invocation and Windows/macOS tests are not run here.
- Three ignored tests are predeclared limitations: unsupported hostile-race containment, CLI inability to inject between-pass mutation, and the broader receipt/fingerprint persistence roadmap. They are not passes.

## Acceptance fixture corrections

The original independent tests had test-generated changes counted as product writes, a successful positive call before a zero-credit negative assertion, all-time `savings.hits` compared with windowed verification counts, and Unix socket names longer than SUN_LEN under long TMPDIR. Corrections use stdin policy input, snapshot after harness writes, move positive control after negatives, derive window totals from paid_off, and Linux fd-relative socket binding. No product safety expectation was removed.

A final manual probe found legacy flag parsing treated `--trusted-staging=false` as true. The checked-feedback path now requires bare flags, rejects duplicate/unknown options and extra IDs; regression included. Ordinary parser behavior outside this path is unchanged.

## Export commands

Compiler: `/tmp/instinct-rc-520fHLXr/hxc --version` => `hxc 2.201.1-alphaprime`.
Formatter: `rustfmt --version` => `rustfmt 1.9.0-stable (59807616e1 2026-04-14)`.

From this worktree root:

```text
for file in src/check/*.hlx tests/check_*.hlx bench/capability/subset.hlx src/consolidation.hlx; do
  /tmp/instinct-rc-520fHLXr/hxc export-rust "$file"
done
for round in 1 2 3; do
  rustfmt --edition 2021 src/check/*.rs tests/check_*.rs bench/capability/subset.rs src/consolidation.rs
done
sha256sum --check docs/helix-exports.sha256
```

Repeated rustfmt rounds are needed because formatting the module root visits child modules and relocates generated marker comments. The fingerprint manifest records final bytes, not a claim that different compiler versions are equivalent.

## Scope and known limits

The supported observed check is artifact names/kinds under a trusted quiescent Unix staging root, not arbitrary scripts, file-content proof or race-proof containment. Legacy bank writers are trusted local principals; receipt hashes are not signatures. A malicious writer can forge a bank and hashes, so local event verification is provenance validation, not authentication.

The full approved capability roadmap is not finished: cross-domain transfer, broader predicates, durable observation-bound replay and economic gains remain unproven. This handoff delivers the narrow Q5 flow using the already implemented check/observation/receipt modules.

The lead owns independent review, clean-branch application, final integration, commits, PRs and releases. No commit/push was performed in this session.
