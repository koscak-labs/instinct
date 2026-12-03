### Fixed
- Test-only: a CLI that refuses before reading its input could exit before the test wrote to its stdin, which failed the run with a broken pipe (`root_grant_is_mandatory` in CI). Every test that feeds a child process now ignores that error and keeps asserting the exit status and output.
