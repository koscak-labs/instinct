### Fixed
- `instinct doctor` reads every Claude Code settings layer: user, project `.claude/settings.json` and local `.claude/settings.local.json`, from the working folder up to the git root, and says which scope supplies each hook or plugin (for example `on (local plugin)`). A `--scope local` install no longer shows as off.
- AGENTS.md: showing Instinct working uses `instinct demo` or a throwaway `INSTINCT_STORE`, so setup leaves no demo lessons in the default bank.
