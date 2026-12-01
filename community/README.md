# Community instincts

What did you learn the hard way that another agent could recognize in time? Share the first move, the evidence that it worked, and the condition that would make it wrong.

The starter pack contains three examples derived from published Instinct trials. Each one credits its source and starts with zero personal outcomes. Creating the pack makes a separate local Helix DB file. Your own bank stays private.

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

You can [propose an instinct with an example](https://github.com/koscak-labs/instinct/issues/new?template=community-instinct.yml) in plain language. To submit the change yourself, follow the steps below.

Add one entry to [lessons.json](lessons.json) and open a pull request. Give it a unique `public-` ID and add matching and nonmatching cues to the benchmark. Credit the contributor, link to public evidence, and describe the observation in terms another person can check. Include a cue that should recall the lesson, a nearby situation that should change the action, and an unrelated cue that should return nothing. Explain what you would measure on a fresh task. Use public or synthetic inputs that you have permission to publish.

Maintainers review the source, run the cues offline and check the proposed method against its exception. A private preference, a machine-specific path or the outcome of an imagined rehearsal belongs in a personal bank. Downloading this pack sends no experience back to the project.
