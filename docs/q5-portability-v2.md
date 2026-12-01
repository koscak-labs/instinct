# Q5 portability correction (v2 local handoff)

Base: `854419f3493d43363ee6d814e1c6613dd6894473`.
Imported integrated Q5 PR head: `4aaf217d3daf8fa711bd20e20f2088b5f3a346ca`.
Local branch: `fix/q5-portability`. No commits, pushes or workflow triggers performed.

## Problem confirmed by upstream CI

macOS temp roots commonly traverse `/var` → `/private/var` or `/tmp` → `/private/tmp`. Rejecting all symlink ancestors made the adapter unusable there. Windows ran Unix-success unit tests even though observation deliberately abstains on non-Unix platforms.

## Changes

- On macOS only, resolve exactly the fixed OS aliases `/var`, `/tmp`, `/etc` to their corresponding `/private/...` targets, only when they are above the named root and the actual symlink target matches. A nonstandard target is refused. No arbitrary ancestor canonicalization.
- Validate raw root spelling first. Trailing separators, dot/dot-dot components, the named root being a symlink, and user-created ancestor/descendant symlinks remain rejected.
- Resolve the known alias only after policy validation and the explicit trusted/quiescent assumption gate. No new ambient access or race-freedom claim.
- Unix positive observation unit tests are cfg-gated. New Windows tests require an unsupported-platform abstention for observation and a checked-hit refusal before creating a bank or lock.
- Checked hits on non-Unix return `check-verified hits are not supported on this platform; nothing recorded` before any bank access.
- macOS integration fixtures use short `/tmp` paths to avoid Unix socket `SUN_LEN` limits and exercise the real system alias. A filesystem fixture requiring distinct case/NFC/NFD names is explicitly ignored on macOS, where stock APFS may collapse them. Pure Unicode predicate tests remain enabled. This skip is not a pass.

## Local gates

- Linux full suite: 408 passed, 0 failed, 3 documented ignored tests.
- Windows GNU: `cargo check --tests --target x86_64-pc-windows-gnu --locked --offline`, no warnings. Compile-only, not Windows MSVC execution.
- WASM release build: pass.
- Export fingerprints: 54/54 pass.
- Pinned compiler: `/tmp/instinct-rc-520fHLXr/hxc` 2.201.1-alphaprime; rustfmt 1.9.0. Changed HLX sources re-exported, Rust formatted in three rounds, fingerprint manifest updated.

Native macOS 15 and Windows 2022 runtime tests are required from the integrator's CI. This handoff is not a claim that those runs passed. Keep PR92 held until they do.

The full v2 patch includes the integrated Q5 content on the declared base. A separate portability-only patch against PR head is supplied for review convenience. Both must be checked against the accompanying manifest. No public release authorization is implied.
