# A fresh agent picked a print-shop test from an audio experiment

A Claude Code session received a prose description of an audio simulation. It encoded the four supplied facts and recorded that muting the drum silenced the monitor. A fresh session got only the print-shop brief, a new vocabulary and access to the same bank. It found the audio lesson without its ID, proposed removing the master plate, and suggested watching whether the poster could still be produced from the existing stencils. The receiver recorded a hypothesis. The experiment included no observation of a real print shop. [Teacher](recorded/teacher.json) · [Receiver and tool call](recorded/instinct.json) · [Bank events](recorded/events.json)

The pasted-note arm proposed the same pair and falsifier. Both agents added prose after the requested JSON object and failed exact output formatting. The first unaided session returned a response that the original parser could not decode. That parser discarded the raw response, so the baseline's substantive answer is unscorable. We preserved the failure, restored the exact teacher lesson and continued with a recorder that retains text on a parse error. None of the three receiver arms was repeated. This trial establishes a working handoff from prose and supplies no comparative accuracy or speed claim. [Pasted reply](recorded/pasted.json) · [Unaided capture failure](recorded/unaided.json) · [Scoring criteria](criteria.md)

The target prompt supplied the intended target predicate, the case ID and domain. The receiver expressed the four target facts itself. The recorded teaching and receiving sessions used Claude Sonnet 5.5 without built-in tools. The Instinct server was the only MCP server in its arm. The public data contains synthetic prompts and tool arguments. [Original protocol snapshot](original-protocol.sha256) · [Runner used to resume the trial](trial.py)

```sh
python3 -B bench/analogy-handoff/replay.py target/debug/instinct
python3 -B bench/analogy-handoff/trial.py target/debug/instinct --out /tmp/instinct-fresh-field-trial
```

Offline replay checks two fresh native MCP processes against the saved teacher and receiver calls. The second command generates new model responses and requires an authenticated Claude Code installation and an unused output directory.
