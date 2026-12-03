# Build with Helix through Instinct

You can write a Helix DB program, change the database runtime, or review a decision that an agent got wrong. Helix DB is the storage layer of Helix, Koščák Labs' own language: the `.hxdb` format and its runtime. It is not related to the HelixDB graph database. Everything in this checkout builds offline with Rust 1.89 or later. Node is used for the integration and browser tests.

## Run your first Helix DB program

```sh
git clone https://github.com/koscak-labs/instinct.git
cd instinct
cargo run --locked --offline --example helix-db -- examples/first-db.hlx
```

The program banks a lesson, verifies it, and prints `Keep the approved headline | ok=1 corrupt=0 corrupt_keys=[]`. Open [the example program](examples/first-db.hlx). Change the stored phrase and its expected value. Run the same command again. Leave the expected value alone on a second edit to see the check fail.

The public workbench compiles a small, documented subset of actual Helix syntax to Rust and runs it against the **same database runtime used by Instinct**. It accepts a `GGGGT # db` declaration, `AAA # fn main()`, `AAC` statements and `TTT # end`. It reports unsupported instructions with their line number. The workbench compiles local code with your account’s permissions. Use examples you trust. Each run gets its own temporary working directory. The reference compiler produces the same output for the bundled exercise.

### See a verified read recover

Run `cargo run --quiet --locked --offline --example helix-db -- examples/verified-recovery.hlx`. The [example](examples/verified-recovery.hlx) changes a pickup sleeve from yellow to green and damages the newest checksum in its temporary file. The read recovers yellow and the verifier identifies the damaged key.

```text
before: green | ok=1 corrupt=0 corrupt_keys=[]
after: yellow | ok=0 corrupt=1 corrupt_keys=["sleeve"]
```

Instinct checks its event journal more strictly. Damage to a feedback event stops recall, because losing that event could bring back a withdrawn lesson.

Portable lessons can be proposed in the [community instincts PR](https://github.com/koscak-labs/instinct/pull/16). Include what the agent should try, one case where that move fails, and evidence another contributor can check. The starter pack is under review.

## Choose a contribution

- **Build the database.** Edit [the public runtime](runtime/helix-db.rs). A change here runs in both the workbench and the shipping engine. Start with `db_putv`, `db_getv` and `db_verify`. Bring a failing fixture and show the result after your change.
- **Review the language integration.** Trace how [an event is stored](src/helix_db.hlx) or how [an agent finds it](src/recall_index.hlx). To see what decides what an agent is told, read the trust rules in [src/trust.hlx](src/trust.hlx): what counts as helped or misled, and when a lesson is quarantined. Include the smallest Helix example that triggers the behavior. For changes beyond the public workbench subset, submit the Helix source and an expected result. Maintainers re-export those modules with the full compiler.
- **Test a real decision.** Share a synthetic or anonymized cue, a successful method, and a different situation where applying it would be wrong. Compare empty-bank and learned outcomes, include misses, and identify what you actually checked. The [badge handoff](bench/relay/README.md) shows the setup.

[Pick a starter issue](https://github.com/koscak-labs/instinct/labels/good%20first%20issue) · [File a Helix review or reproduction](https://github.com/koscak-labs/instinct/issues/new?template=helix-review.yml)

## Check your change

When behavior changes, reread the first paragraph under `# Instinct` in `README.md` and `CRATE.md` (the crates.io page). Keep the English paragraphs identical. Someone new should be able to say what Instinct does, how it works, and when they would use it, in their own words. Use an example that works in the version being released. Keep command names, architecture, and benchmarks below the introduction. If the promise changes, update the Japanese and Simplified Chinese introductions and the short package description in `Cargo.toml` too. GitHub reflects the merged README; crates.io shows the README and description packaged with each published version.

```sh
cargo test --offline --locked
cargo build --offline --locked --bin instinct --target-dir target
INSTINCT_TEST_BIN="$PWD/target/debug/instinct" node --test tests/helix-db.test.mjs
```

Every Helix source (`.hlx`) and its generated Rust export carries its own pin: a `<file>.sha256` next to it (for example `src/tripwire.rs.sha256`) holding the `sha256sum` line for that file. `tools/check-pins.sh` verifies all pins and fails on any Helix source or export without one; CI runs it. After you edit or re-export a file, run `tools/pin.sh src/tripwire.hlx src/tripwire.rs` to refresh just those pins. Because each file has its own pin, two pull requests conflict only when they change the same Helix file.

Add your release note as `changelog.d/<short-slug>.md` (see `changelog.d/README.md`) and leave `CHANGELOG.md` alone; only release pull requests edit it, and CI fails any other one that does.

Open a pull request with the behavior you changed, the exact command you ran and the observed result. Runtime changes can be reviewed here independently of the full compiler. Maintainers can carry accepted changes upstream. Instinct, the workbench and the embedded DB runtime in this distribution are Apache-2.0. [License](LICENSE)
