### Added
- `instinct check pack activate --input QUARANTINE_FILE --confirm DIGEST --output NEW_FILE` promotes a reviewed quarantined package to activated state. Requires the exact package digest from the quarantine file; a modified file or wrong digest is rejected. The activated envelope records owner review but grants no bank authority. No code execution, no network.
