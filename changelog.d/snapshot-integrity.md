### Added
- `instinct check integrity --input FILE|-` checks caller-supplied parent/child key inventories for duplicate keys, orphan references and missing required parents. Completeness and constraints must be explicit; no database is opened, SQL executed or action authorized.
