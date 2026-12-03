# Releasing

A release is one pull request. Nothing else is done by hand.

1. Branch `release/X.Y.Z` from main.
2. Run `tools/bump-version.sh X.Y.Z`. It moves every version string (Cargo.toml, the instinct-cli entry in Cargo.lock, both plugin.json files, server.json, gemini-extension.json, the skill, both llms.txt files, the bug-report placeholder and the `--tag vX.Y.Z` cargo lines) and folds every `changelog.d/*.md` fragment and the old `## Unreleased` bullets into a new `## X.Y.Z - DATE` section (leaving `## Unreleased` empty) and deletes the fragments. Every other pull request adds its own `changelog.d/<short-slug>.md` and never edits CHANGELOG.md; CI enforces that.
3. Add a `## X.Y.Z` section to RELEASE.md (prose, so this one is a human edit), then run `tools/bump-version.sh --check`.
4. Open the pull request, run the `candidate.yml` and `portable.yml` workflows on it, and merge it when `verify` and `portable (windows-2022)` are green.
5. On merge, `tag-release.yml` tags `vX.Y.Z` at the merge commit and starts `release.yml`. That builds the five binaries and the bundle, publishes `SHA256SUMS`, marks the release Latest, publishes `instinct-cli` to crates.io and then the MCP Registry.

`tests/version_strings.rs` fails if any version string disagrees with Cargo.toml, so a forgotten place is caught before the merge.
