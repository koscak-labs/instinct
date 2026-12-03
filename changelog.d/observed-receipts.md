### Added
- `instinct check observe-receipt` and `observe-replay` produce compact inventory-metadata receipts and reobserve an explicitly granted root to check them. Digests do not authenticate history or hash file contents; replay distinguishes matching metadata from the current policy verdict and never authorizes actions.
