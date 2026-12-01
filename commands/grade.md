---
description: Grade this repo's agent memory file (CLAUDE.md, AGENTS.md, .cursorrules) with instinct audit
allowed-tools: Bash(instinct audit *), Bash(ls *), Bash(sh *)
---
## Audit output

Grade:
!`F=$(ls CLAUDE.md AGENTS.md .cursorrules 2>/dev/null); if [ -z "$F" ]; then echo "no CLAUDE.md, AGENTS.md or .cursorrules in $(pwd)"; else instinct audit $F 2>&1; fi || true`

Share line:
!`F=$(ls CLAUDE.md AGENTS.md .cursorrules 2>/dev/null); [ -z "$F" ] || instinct audit $F --share 2>&1 || true`

Show the user the grade and the numbers above as printed, then the `--share` line on its own so it can be copied. If the grade is C or worse, name the single biggest file or section to move into Instinct lessons, with `instinct import FILE` (dry run by default) as the next step. If no file was found, say so and stop.
