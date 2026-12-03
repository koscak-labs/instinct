# Read-only observation receipts

```sh
instinct check observe-receipt --root /absolute/staging --input policy.json
instinct check observe-replay --root /absolute/staging --input replay.json
```

Creation accepts the existing inventory policy. Replay accepts exactly `{ "policy": POLICY, "receipt": RECEIPT }`. Both require a fresh explicit command-line root grant. Paths embedded in the input never grant filesystem access. No bank, receipt store or network is opened; results are printed to stdout. The caller chooses whether and where to save them.

A complete observation produces an `instinct.observed-receipt/v1` record containing adapter revision, root/grant/policy/metadata identities, the aggregate inventory-check verdict, the explicit trusted-quiescent-staging assumption, and a domain-separated SHA-256 digest. Raw root paths and inventory names are omitted. Hashes of guessable names are not anonymization. File contents are not read or hashed. Incomplete observation produces abstention and no receipt digest.

Replay validates the supplied receipt structure and digest before reobserving the explicitly granted root. It compares all canonical receipt fields against a fresh observation. `matches_current_metadata` means the supplied record matches current metadata and policy; it does not authenticate the record's history. A caller can forge an internally consistent digest. The result explicitly reports `authentication: none`, `historical_truth_verified: false`, `content_hashed: false`, and `authorization: not_evaluated`.

Replay's `verdict` describes identity comparison, while `current_check_verdict` describes the inventory policy. A receipt can match a currently failing inventory: replay then returns `verdict: pass` and `current_check_verdict: fail`. Never interpret the former as approval to release, send, delete or perform another action.

Changed policy, root or observed metadata causes replay failure. Missing staging assumptions or unsupported observation platforms abstain. Symlink/race/path/permission restrictions are exactly those of the existing inventory adapter; two observations do not remove TOCTOU or establish content equality. Standalone receipts are not accepted as check-verified hit events and cannot promote lessons.

Inputs are bounded to 1 MiB, outputs to 64 KiB. Replay's envelope counts toward the input limit; a near-limit policy may need a smaller representation before wrapping. Unknown fields and duplicate JSON keys are rejected. No automatic persistence, activation, imported authority or historical authenticity is implemented.
