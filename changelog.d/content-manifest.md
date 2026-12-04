### Added
- `instinct check content --root ABS_DIR --input FILE|-` verifies exact inventory, lengths and SHA-256 values in an explicitly granted trusted staging tree. Reads are bounded to 64 MiB, visible mutations abstain, and missing assumptions read no content. This is not a hostile-race boundary or permission to publish.
