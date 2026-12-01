# Use a discovery on a new problem

A graph-coloring agent finds that pinning a color loses the optimum as soon as the colors carry different costs. A scheduling agent later faces two rooms that look interchangeable. It can recall that lesson, test the two rooms against the actual timetable, and decide whether it can skip duplicate work.

## Save a method

Use ordinary `instinct bank` or `instinct_bank` for your own discoveries. Record the failed or successful move, the conditions under which it was tried, the exact observation and one change that could break it. A useful HOW tells the next agent what to test. Include a reproducible artifact in EVIDENCE. Personal findings stay in the selected local bank.

Two opt-in examples ship with the engine. Add either to the current bank, optionally scoped to a project.

```sh
instinct research learn --kind room-swap --project timetables
instinct decide --q "Can two rooms be interchanged in this timetable?" --project timetables
instinct research status --kind room-swap --project timetables
```

Record what happened after acting on the lesson. Supply the returned lesson ID and a stable identifier for that observation. Retrying the same keyed verdict counts once.

```sh
instinct hit LESSON_ID --outcome-id timetable-17 --note "Enumerated one representative per pair and matched the full optimum."
```

Use a miss if the advice misled you. A lookup alone earns no hit. The status command reads the bank's hit and miss counts. These describe observed usefulness. The mathematical authority for a search cut comes from checking the current input.

## Check the problem you will search

Export the exact fixed graph or complete scheduling model from the solver. Save each input alongside its decision to replay it after changes. A standalone install provides complete example inputs through `instinct research example` and the MCP tool `instinct_research_example`. This command runs an included example end to end.

```sh
instinct research example --kind room-swap | instinct research check --kind room-swap --input -
```

From a repository checkout:

```sh
instinct research check --kind room-swap --input bench/research/rooms/equivalent.json
instinct research check --kind ramsey-core --input bench/research/ramsey/core34.json
```

The same CLI reads stdin with `--input -`. MCP clients call `instinct_research_check` with `kind` and an `input` object containing the model itself. Both paths use the same local checker and work offline. Numeric fields require exact integer literals. The input limit is 1 MiB, including the envelope on MCP.

| Decision | Solver action |
| --- | --- |
| `prune` | Discard this exact Ramsey branch. The specified exclusions cannot both hold in any completion of the submitted core. |
| `keep_representative` | For the proposed room swap, keep one complete assignment per orbit, including fixed points. Apply a swap globally to every event. Restore the other orientations if enumerating all labeled schedules. |
| `explore` | Keep searching. The checker has established no exclusion. |
| Invalid request | Repair the model or use full search. The CLI exits with an error and MCP returns a tool or protocol error. |

Only the two documented model families have a checker. A new cross-domain analogy can be banked and tested immediately. To give it authority to cut search, contribute a versioned checker, an independent oracle or replayable proof, at least one counterexample and evidence from a different problem. [Models, fixtures and experiments](https://github.com/koscak-labs/instinct/tree/main/bench/research)
