---
description: Grade this repo's agent memory file (CLAUDE.md, AGENTS.md, .cursorrules) with instinct audit
---
Grade this repo's agent memory file.

1. In the repo root run `F=$(ls CLAUDE.md AGENTS.md .cursorrules 2>/dev/null); instinct audit $F`. If no such file exists, say so and stop.
2. Run `instinct audit $F --share`.
3. Show the grade and numbers as printed, then the `--share` line on its own so it can be copied. If the grade is C or worse, name the biggest section to move into Instinct lessons, with `instinct import FILE` (dry run by default) as the next step. Do not invent numbers.
