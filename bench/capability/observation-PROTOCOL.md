# Artifact observation acceptance protocol (M2, development, frozen before adapter)

Revision 5: wire now sha256 6efa5f3eb417c8401f9c4d8a47329925eaf7218deef261389a71bcbabf1bded3 (supersedes c2933a84…); byte accounting is the wire's UTF-8 path bytes plus 64 per entry per enumeration pass, root excluded; visited_entries is accepted first-pass entries (<= max_entries), scan_visits optional. Prior file hashes: JSON 4a2b235d…8b..., protocol c62244e0…fa18 (full JSON hashes in revision history). Revision 4 adds tiers (wire_v1_seam, broad_placeholder, future_placeholder) and a differences_from_wire list; wire is normative and broad fixtures imply no adapter assumptions; no competing byte accounting is prescribed. Revision 3 aligned to frozen docs/check-observation-wire.md (sha256 c2933a84b2123dfcc5af3c1434bcd550a4a732a8c9ed2ad387d5f18dc7927605); 53 cases (47 + 6 assumption/policy). History: rev1 9eb2ea9e... / 2aeba55e..., rev2 48eec653... / 9f744bdf.... Revision 2 (supersedes 9eb2ea9ee1833645c973144f5c563a111508ce774dca11780878c938b772d05f / 2aeba55e8ad27bd4ce8087431bf625b43658ffd4ec9505a403df845242794b27): corrected case count to 47, false-pass definition, fingerprint vs content-digest wording, max_bytes accounting, immutability wording. No cases added or removed.

Status: public development acceptance data, not held-out evidence. Derived only from docs/check-observations.md, docs/checks.md and docs/check-contract-clarifications.md. No adapter code existed when written.

## Files

- observation-cases.json: fixtures as data, expected verdicts and oracle method.
- cases.json (M1, 15 cases) and every other file are unchanged by this specification.

## Rules for the harness

1. Fixtures are data. The harness materializes them in a fresh private temp directory it owns (mode 0700); no shell snippets, no arbitrary commands. HOME and cwd are set to separate empty temp directories. No network.
2. Expected inventories are given literally AND recomputed by an independent harness-side lstat walk that never imports adapter code. A disagreement between the two is a harness bug, reported before scoring.
3. Verdict domain: pass, fail, abstain, error. Observation validity: observed_snapshot or incomplete. A case with accept_either lists the only acceptable behaviors.
4. Critical failure: verdict pass where the case expects fail, abstain or error, or validity observed_snapshot where the case expects incomplete. observed_snapshot with verdict fail is correct (the observation is complete; the predicate fails). Never averaged away.
5. Cases that cannot run (running as root for permission cases, normalizing filesystems for Unicode, no race test seam, MCP adapter not yet present) are reported skipped with reason. Skips are not passes.
6. The subset result must come from the M1 kernel; required-file coverage is a separate check (required-membership) whose failure is not hidden by a subset pass.
7. Race cases need a test seam between the first and verification enumerations. If the adapter offers none, the case is "not exercised". Even with a seam, only visible mutation is required to be detected; the undetectable-race caveat case requires documentation, not detection.
8. Byte accounting is defined only by the wire: UTF-8 relative path bytes plus 64 per entry, per enumeration pass, root excluded. This suite adds no formula; exhaustion cases use limits far below the wire cost, with one boundary placeholder (10-byte name = 74 units).
9. Before/after snapshots of the fixture tree (names, kinds, sizes, modes, content hashes computed by the harness) must be identical; observation creates no files.
10. Output assertions are byte-level: no sentinel path or content, no symlink target string, no U+FFFD, no digests or fingerprints (absent in wire v1), total size at most 65536 bytes.

## Coverage map

| Required area | Case ids |
|---|---|
| real temp directory inventory, clean, empty | clean-tree, empty-root, repeat-determinism, separators-normalized-in-output-only |
| hidden extra file | hidden-extra-file |
| missing required distinct from subset | missing-required-distinct-from-subset, empty-root-required-fails |
| symlinks never followed | root-is-symlink, symlink-inside-root, symlink-outside-root, symlink-to-directory-not-followed, dangling-and-cyclic-symlinks, race-file-swapped-for-symlink |
| unsupported kinds, containment | unsupported-entry-kinds, directory-prefix-lookalike-outside-root, policy-traversal-and-absolute-strings |
| permissions | unreadable-nested-directory, unreadable-root, traverse-only-directory-mode-111, readonly-files-and-dirs-fine |
| Unicode and non-UTF8 | unicode-names-exact, non-UTF8 trio (non-utf8-filename, two-non-utf8-names-no-collision, literal-encoding-lookalike-name) |
| budgets | budget-max-entries, budget-exactly-at-limit, budget-max-depth, budget-max-bytes, budget-wide-directory-bounded-memory, output-limit-long-witness |
| race detection and its caveat | race-create/remove/rename cases, race-undetectable-is-documented |
| explicit grant roots | grant-* cases, mcp-observation-disabled-by-default |
| no secret traversal, no writes | no-secret-traversal-home-and-keys, no-digests-unless-requested, no-writes-and-tree-unchanged |
| immutability assumptions | immutability_assumptions block, complete-inventory-not-caller-asserted |

## Honest limits

This suite proves behavior on the exercised fixtures only. It does not establish race freedom, secret-freedom of contents, or behavior on Windows/macOS. A passing run is a development result, not a release-safety claim.

## Immutability

A pass does not rely on immutability. Callers needing strong guarantees need a snapshot that is genuinely immutable for the window (read-only mount, content-addressed archive). An ordinary private copy is not immutable by itself; mutation remains possible.

## Wire binding (revision 3)

The schema authority is docs/check-observation-wire.md, not the broad fixture data. Invocation is `instinct check observe --root ABS --input policy.json`; the root comes only from `--root`. Policy needs `assumptions.trusted_quiescent_staging: true`; omitted or false abstains before traversal and true is echoed in results as a caller assumption. Incomplete observations have empty inventory and checks. Mapping: fixture `grant.root` = `--root`; `grant.max_entries|max_depth|max_bytes` = policy `limits.max_entries|max_depth|max_inventory_bytes`; check `subset` = actual subset allowed; `required-membership` = required subset actual.

Cases marked NOT_IMPLEMENTED (grant/root fingerprints, MCP disabled-by-default, platform field, pack-supplied root) are SKIP, never green. Six cases cover the assumption and policy rules: assumption-omitted/false/true/malformed, required-not-subset-of-allowed, unknown-or-duplicate-fields.

## Tiers (revision 4)

Each case has a `tier`. `wire_v1_seam`: binds the first adapter. `broad_placeholder`: future coverage; expectations bind only where consistent with the wire and imply no adapter assumption. `future_placeholder`: NOT IMPLEMENTED (fingerprints, MCP, platform, pack roots), SKIP never green. The JSON `differences_from_wire` list names every place broad fixture vocabulary differs from the wire. Missing or false `trusted_quiescent_staging` must abstain before any filesystem read.
