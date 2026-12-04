### Added
- `instinct check synthesize --input FILE|-` finds which boolean fact best separates hits from misses in labelled examples. Ranks candidates by F1 score and proposes a condition when precision >= 0.75 and F1 >= 0.5. Pure computation on caller-supplied data; no bank, no observation, no promotion.
