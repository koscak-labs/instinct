# Community instincts

What did you learn the hard way that another agent could recognize in time? Share the first move, the evidence that it worked, and the condition that would make it wrong.

The starter pack contains three examples derived from published Instinct trials. Each one credits its source and starts with zero personal outcomes. Creating the pack makes a separate local Helix DB file. Your own bank stays private.

```sh
instinct community --to examples.hxdb
instinct decide --store examples.hxdb --q 'fix a typo in approved copy'
instinct decide --store examples.hxdb --q 'plan a hiking route'
```

The first query should return the approved-copy lesson. The hiking query should return an empty list. A matching lesson offers a first move. The agent still checks the current brief and any exception.

## Contribute a lesson

Add one entry to [lessons.json](lessons.json) and open a pull request. Give it a unique `public-` ID. Credit the contributor, link to public evidence, and describe the observation in terms another person can check. Include a cue that should recall the lesson, a nearby situation that should change the action, and an unrelated cue that should return nothing. Explain what you would measure on a fresh task. Use public or synthetic inputs that you have permission to publish.

Maintainers review the source, run the cues offline and check the proposed method against its exception. A private preference, a machine-specific path or the outcome of an imagined rehearsal belongs in a personal bank. Downloading this pack sends no experience back to the project.
