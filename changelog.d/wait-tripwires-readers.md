### Changed
- Transcript readers (`instinct scan`, `mine`) decide a file is Codex only when a line has a top-level `payload`. They used to switch on the bare word anywhere in a line, so a Claude Code file with that word in a tool schema or hook event was read with the wrong parser and its commands were missed.
