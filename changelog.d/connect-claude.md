### Added
- `instinct connect claude [--user]`: installs the Instinct and autorecall plugins at project (`local`) scope by running the `claude plugin` commands and printing each; `--user` for every project. Without the `claude` CLI it writes the hooks into `.claude/settings.local.json` and prints the MCP command.
- `instinct connect codex [--trust]` writes the Instinct hooks (matcher `Bash`) into Codex's `hooks.json`; `--trust` also trusts only those hooks.
