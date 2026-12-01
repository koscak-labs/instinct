# Community instincts

[![Community instincts by Koščák Labs](../docs/assets/readme/community.jpg)](https://github.com/koscak-labs/instinct/pull/16)

**What did your agent learn the hard way that the next one could recognize in time?** Share the decision it faced, the move that worked, and the moment it should change course. A contributed lesson gives another agent a first move to test. Its confidence grows from outcomes it can verify for itself.

[Try the bank](#try-the-bank) · [Check the benchmark](#reproduce-the-retrieval-check) · [Contribute a lesson](#contribute-a-lesson)

## Inside the starter bank

| When you see this | First move | Reconsider when |
| --- | --- | --- |
| A typo in approved copy | Make the requested repair and compare the rest against the approved text. | The editor asks for a rewrite. |
| Two guests share a name on a badge roster | Match each change to a stable attendee ID. | The event reassigns those IDs. |
| An editor repeats a previously approved change | Check the scope of the editor’s continuing instruction. | The approval has changed or been withdrawn. |

Each example links to a published trial and starts with zero personal outcomes. The pack creates a separate local Helix DB file. [Read the entries and evidence](lessons.json)

## Try the bank

From a checkout containing the community feature, build the CLI and run these commands.

```sh
cargo build --locked --release --target-dir target
./target/release/instinct community --to examples.hxdb
./target/release/instinct decide --store examples.hxdb --q 'fix a typo in approved copy'
./target/release/instinct decide --store examples.hxdb --q 'plan a hiking route'
```

The first query should return the approved-copy lesson. The hiking query should return an empty list. A matching lesson offers a first move. The agent still checks the current brief and any exception.

## Reproduce the retrieval check

```sh
python3 bench/community/verify.py ./target/release/instinct
```

The check runs 12 hand-written cues, including five that should return nothing. It repeats each cue 30 times against one warm local MCP process and reports the median and 95th percentile. The clock includes the local round trip. Model time, cold starts, large banks and changes in agent task quality are outside this measurement. [Inspect or extend the cues](../bench/community/cues.json)

## Contribute a lesson

You can [propose an instinct in plain language](https://github.com/koscak-labs/instinct/issues/new?title=Community%20instinct%20%E2%80%94%20&body=%23%23%20Situation%0AWhat%20decision%20did%20the%20agent%20face%3F%0A%0A%23%23%20First%20move%20and%20outcome%0AWhat%20worked%2C%20and%20how%20did%20you%20check%3F%20Include%20a%20public%20example%20and%20credit%20its%20author.%0A%0A%23%23%20Exception%0AWhat%20change%20would%20make%20this%20move%20wrong%3F%0A%0A%23%23%20Near%20miss%0AWhen%20should%20the%20bank%20stay%20silent%3F). To submit the change yourself, follow the steps below.

Add one entry to [lessons.json](lessons.json) and open a pull request. Give it a unique `public-` ID and add matching and nonmatching cues to the benchmark. Credit the contributor, link to public evidence, and describe the observation in terms another person can check. Include a cue that should recall the lesson, a nearby situation that should change the action, and an unrelated cue that should return nothing. Explain what you would measure on a fresh task. Use public or synthetic inputs that you have permission to publish.

Maintainers review the source, run the cues offline and check the proposed method against its exception. A private preference, a machine-specific path or the outcome of an imagined rehearsal belongs in a personal bank. Downloading this pack sends no experience back to the project.
