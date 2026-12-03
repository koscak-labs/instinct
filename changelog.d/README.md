# Changelog fragments

Do not edit `CHANGELOG.md` in a pull request. Add one file here instead, named after your change: `changelog.d/<short-slug>.md`.

The first line names the category, then one bullet (or a few) per user-visible change:

```markdown
### Added
- `instinct example --flag`: what it does, in one or two sentences, with the number that backs it if there is one.
```

The category is `### Added`, `### Changed` or `### Fixed`. Write the bullet the way it should read in the release notes, accurate to the code. A pull request that only changes tests, benches or internals can skip the fragment.

The release pull request runs `tools/bump-version.sh X.Y.Z`. It moves every bullet from this folder (and anything still under `## Unreleased`) into the new `## X.Y.Z - DATE` section, sorted into Added, Changed and Fixed, and deletes the fragments. Only a `release/*` pull request may change `CHANGELOG.md`; CI fails any other pull request that does.
