### Added
- `instinct scan` now replays every distinct shell command in the window through the fix rules and the tripwire matcher inside one process, so a month of history takes seconds instead of one process per command. It reports distinct commands, rewrites by rule, tripwire warnings by title and a sample of rewrites as the changed window only (redacted before it is cut). `--format json` is accepted next to `--json`, and the JSON gains a `replay` object.

### Changed
- The tripwire count in `instinct scan` uses the same command-aware word matcher as `instinct guard`, so the numbers agree with what the hook would have said.
