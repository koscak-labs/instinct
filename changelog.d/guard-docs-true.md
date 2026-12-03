### Fixed
- Docs no longer say the guard "never rewrites". It never blocks, but by default `instinct fix` rewrites a few known-dangerous commands (`rm -rf $VAR/`, `git push --force`, `pgrep -f` in wait loops, deadline-less poll loops), tells the agent in one line, and permission rules judge the rewritten command. `INSTINCT_FIX=0` turns it off.
