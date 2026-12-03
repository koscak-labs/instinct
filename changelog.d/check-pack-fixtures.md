### Added
- `instinct check pack verify --input FILE|-` evaluates up to 64 explicitly synthetic fixtures carried in an exported package. The package digest binds fixture data and labels; verification writes nothing, reports mismatches and fuel exhaustion, and never promotes or activates a check. Caller-declared synthetic examples are not independently observed evidence.
