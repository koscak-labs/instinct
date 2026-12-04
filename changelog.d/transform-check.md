### Added
- `instinct check transform --input FILE|-` verifies that produced artifacts match declared invariants (format, size, hash, dimensions or any named property). Compares caller-supplied expected vs actual properties per artifact; all must pass for the check to pass. Pure comparison; no file access, no bank, no observation.
