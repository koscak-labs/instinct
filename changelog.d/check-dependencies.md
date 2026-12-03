### Added
- `instinct check dependencies --input FILE|-` evaluates up to 32 explicit checks in dependency order, rejects cycles and conflicting scopes, and abstains on unmet prerequisites. It reuses the bounded kernel and executes no actions; results are not cached or authorized.
