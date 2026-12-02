# Receipt boundary clarification

Original wire freeze: `check-receipt-wire.md` SHA256 1c12ec0af005f971f2180bba19906ae55cfe348ee8497f785fefcf5e4ce96ff7. Preserve it as original evidence; this record resolves a reproduced round-trip boundary defect.

## Replay envelope overhead

A valid request at the pure check's nesting limit can create a receipt but the added replay object previously made it unparsable. Replaying a receipt must not fail merely because the envelope adds a level.

- Ordinary check/receipt input remains at most 1 MiB and JSON depth 64.
- Replay envelope permits at most 1 MiB + 4096 bytes and JSON depth 65.
- The extracted request is revalidated by the normal kernel with the unchanged 1 MiB / depth 64 limits.
- The receipt object remains bounded by its exact schema and field lengths. No arbitrary additional payload can use the overhead allowance.
- The replay CLI alone reads the extra envelope budget; all other CLI modes retain the ordinary cap.
- Shared parser may expose a narrowly scoped `parse_with_limits` helper; its normal `parse` keeps the old constants. No global limit change.

This supports a compact standard-serialized valid request plus the fixed-size receipt and wrapper. Arbitrarily excessive outer whitespace or escaped re-encodings are still subject to the envelope limit; this is not unlimited transport. The extracted request's serialized bytes remain checked, and errors stay bounded.

## Privacy of replay

A receipt digest is a confirmation oracle for low-entropy facts, and replay provides a yes/no confirmation for a guessed request. Receipt output is therefore private by default, even though it contains no raw fact values. There is no automatic export, remote lookup endpoint or sharing grant in this increment. Later sharing must exclude private input/result hashes as well as plaintext; callers holding a receipt must treat it as sensitive evidence. Canonicalization and cryptographic hashing do not anonymize the facts.

## Independent controls

- The existing 30-level all-wrapped request must create and replay consistently; 29-level control remains consistent.
- At the ordinary request byte boundary, compact valid request plus generated receipt fits the replay overhead and replays.
- Inner request beyond 1 MiB or depth 64 still errors, even inside the larger envelope.
- Replay envelope beyond its own size/depth cap errors without panic or side effects.
- Normal check/receipt still reject ordinary over-limit inputs.

The original observed failure was `check receipt` exit 0 followed by `check replay` exit 2, `invalid_json: nesting deeper than 64`. This change fixes round-trip usability, not trust or authorization semantics.
