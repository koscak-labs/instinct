#!/bin/sh
# Bump Instinct to a new release version in every place a release touches.
#
#   tools/bump-version.sh X.Y.Z [--date YYYY-MM-DD] [--root DIR]
#   tools/bump-version.sh --check [--release] [--root DIR]
#
# Updates: Cargo.toml, Cargo.lock (the instinct-cli entry only), both plugin.json files, server.json (2 places),
# gemini-extension.json, skills/instinct/SKILL.md, llms.txt and docs/llms.txt ("Version X"), the bug-report
# placeholder, and the `--tag vX.Y.Z` cargo lines in AGENTS.md and the three READMEs. In CHANGELOG.md it keeps an
# empty "## Unreleased" and puts the old Unreleased bullets plus every changelog.d/*.md fragment (see
# changelog.d/README.md) under "## X.Y.Z - DATE", then deletes the fragments.
#
# RELEASE.md is prose and stays a human edit: add the "## X.Y.Z" section yourself. --check changes nothing; it
# fails when any of the places above disagrees with the Cargo.toml version; with --release it also fails while
# changelog.d still holds fragments. No dependencies beyond sh, sed, awk, grep.
set -eu

mode=bump new="" date="$(date -u +%Y-%m-%d)" root="" release=no
while [ $# -gt 0 ]; do
  case "$1" in
    --check) mode=check ;;
    --release) release=yes ;;
    --date) shift; date="${1:?--date needs YYYY-MM-DD}" ;;
    --root) shift; root="${1:?--root needs a directory}" ;;
    -h|--help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    -*) echo "unknown option: $1" >&2; exit 2 ;;
    *) [ -z "$new" ] || { echo "one version only" >&2; exit 2; }; new="$1" ;;
  esac
  shift
done
here=$(cd "$(dirname "$0")" && pwd)
[ -n "$root" ] || root=$(cd "$here/.." && pwd)
cd "$root"

current=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[ -n "$current" ] || { echo "no version in Cargo.toml" >&2; exit 1; }
semver='^[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*$'

TAG_FILES="AGENTS.md README.md README.ja.md README.zh-CN.md llms.txt docs/llms.txt"
JSON_FILES=".claude-plugin/plugin.json plugins/instinct-autorecall/.claude-plugin/plugin.json server.json gemini-extension.json"
dot() { printf '%s' "$1" | sed 's/\./\\./g'; }

# Fragment files waiting for the next release (changelog.d/*.md except the README), one per line.
fragments() { for f in changelog.d/*.md; do [ -f "$f" ] || continue; [ "$f" = changelog.d/README.md ] || echo "$f"; done; }

# Print one line per place that does not carry version $1.
stale() {
  v=$1 re=$(dot "$1")
  grep -q "^version = \"$re\"\$" Cargo.toml || echo "Cargo.toml: version is not $v"
  lock=$(awk '/^name = "instinct-cli"$/ { f = 1; next } f && /^version = / { print; exit }' Cargo.lock)
  [ "$lock" = "version = \"$v\"" ] || echo "Cargo.lock: instinct-cli entry is not $v"
  for f in $JSON_FILES; do
    n=$(grep -c '"version":' "$f" || true)
    ok=$(grep -c "\"version\": \"$re\"" "$f" || true)
    [ "$n" -ge 1 ] && [ "$n" = "$ok" ] || echo "$f: not every \"version\" is $v"
  done
  grep -q "^  version: \"$re\"\$" skills/instinct/SKILL.md || echo "skills/instinct/SKILL.md: metadata version is not $v"
  grep -q "placeholder: instinct $re\$" .github/ISSUE_TEMPLATE/bug-report.yml || echo ".github/ISSUE_TEMPLATE/bug-report.yml: placeholder is not $v"
  for f in llms.txt docs/llms.txt; do
    grep -q "Version $re" "$f" || echo "$f: \"Version $v\" missing"
  done
  for f in $TAG_FILES; do
    grep -q -e "--tag v$re instinct-cli" "$f" || echo "$f: cargo line is not pinned to v$v"
    other=$(grep -o -e '--tag v[0-9][0-9.]*' "$f" | grep -v -e "--tag v$re\$" || true)
    [ -z "$other" ] || echo "$f: another tag is pinned: $other"
  done
  grep -q "^## $re - " CHANGELOG.md || echo "CHANGELOG.md: no \"## $v - DATE\" heading"
  [ "$(grep -c '^## Unreleased$' CHANGELOG.md)" = 1 ] || echo "CHANGELOG.md: expected one \"## Unreleased\" heading"
  grep -q "^## $re\$" RELEASE.md || echo "RELEASE.md: no \"## $v\" section (write it by hand)"
  if [ "$release" = yes ]; then
    left=$(fragments)
    [ -z "$left" ] || echo "changelog.d still holds fragments: $left"
  fi
}

if [ "$mode" = check ]; then
  out=$(stale "$current")
  if [ -n "$out" ]; then printf '%s\n' "$out" >&2; exit 1; fi
  echo "version strings agree on $current"
  exit 0
fi

[ -n "$new" ] || { echo "usage: tools/bump-version.sh X.Y.Z [--date YYYY-MM-DD] [--root DIR] | --check" >&2; exit 2; }
printf '%s' "$new" | grep -q "$semver" || { echo "not a plain X.Y.Z version: $new" >&2; exit 2; }
printf '%s' "$date" | grep -q '^[0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}$' || { echo "date must be YYYY-MM-DD: $date" >&2; exit 2; }
[ "$new" != "$current" ] || { echo "already at $current" >&2; exit 2; }
grep -q '^## Unreleased$' CHANGELOG.md || { echo "CHANGELOG.md has no \"## Unreleased\" heading" >&2; exit 1; }
if grep -q "^## $(dot "$new") - " CHANGELOG.md; then echo "CHANGELOG.md already has a section for $new" >&2; exit 1; fi
# Build the new CHANGELOG first, so a malformed fragment or an empty release changes nothing.
frags=$(fragments | tr '\n' ' ')
awk -v new="$new" -v date="$date" -v frags="$frags" -f "$here/fold-changelog.awk" CHANGELOG.md > CHANGELOG.md.bump.tmp \
  || { rm -f CHANGELOG.md.bump.tmp; echo "changelog not folded; nothing was changed" >&2; exit 1; }

old=$(dot "$current")
# Edit in place without sed -i (BSD and GNU differ): write a copy, then move it over.
edit() { file=$1; shift; sed "$@" "$file" > "$file.bump.tmp" && cat "$file.bump.tmp" > "$file" && rm -f "$file.bump.tmp"; }

awk -v old="$current" -v new="$new" '
  !done && $0 == "version = \"" old "\"" { print "version = \"" new "\""; done = 1; next }
  { print }' Cargo.toml > Cargo.toml.bump.tmp && cat Cargo.toml.bump.tmp > Cargo.toml && rm -f Cargo.toml.bump.tmp
awk -v old="$current" -v new="$new" '
  /^name = "instinct-cli"$/ { f = 1 }
  f && $0 == "version = \"" old "\"" { print "version = \"" new "\""; f = 0; next }
  { print }' Cargo.lock > Cargo.lock.bump.tmp && cat Cargo.lock.bump.tmp > Cargo.lock && rm -f Cargo.lock.bump.tmp
for f in $JSON_FILES; do edit "$f" "s/\"version\": \"$old\"/\"version\": \"$new\"/"; done
edit skills/instinct/SKILL.md "s/^  version: \"$old\"\$/  version: \"$new\"/"
edit .github/ISSUE_TEMPLATE/bug-report.yml "s/placeholder: instinct $old\$/placeholder: instinct $new/"
for f in llms.txt docs/llms.txt; do edit "$f" "s/Version $old/Version $new/"; done
for f in $TAG_FILES; do edit "$f" "s/--tag v$old instinct-cli/--tag v$new instinct-cli/"; done
cat CHANGELOG.md.bump.tmp > CHANGELOG.md && rm -f CHANGELOG.md.bump.tmp
for f in $frags; do rm -f "$f"; done

echo "bumped $current -> $new ($date)"
left=$(stale "$new" | grep -v '^RELEASE.md' || true)
if [ -n "$left" ]; then printf 'left behind:\n%s\n' "$left" >&2; exit 1; fi
grep -q "^## $(dot "$new")\$" RELEASE.md || echo "next: add a \"## $new\" section to RELEASE.md, then run tools/bump-version.sh --check"
