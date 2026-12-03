### Added
- `instinct continue-tasks --session ID --tasks-dir ABS_DIR`: an explicit opt-in Stop-hook adapter that asks the agent to continue unfinished, unblocked tasks of exactly one session. Never installed by default, never edits settings or tasks, silent on recursive Stop events, wrong sessions and malformed state. See docs/task-continuation.md.
