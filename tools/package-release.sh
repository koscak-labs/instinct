#!/usr/bin/env bash
# Package one built `instinct` executable as instinct-cli-<target>-v<version>.<tgz|zip>.
# Usage: tools/package-release.sh <target> <path-to-binary> <out-dir>
# The version comes from Cargo.toml. The archive holds the executable, LICENSE and NOTICE at its
# top level, which is the layout the cargo-binstall metadata in Cargo.toml expects.
set -euo pipefail

target=${1:?usage: package-release.sh TARGET BINARY OUT_DIR}
binary=${2:?usage: package-release.sh TARGET BINARY OUT_DIR}
out=${3:?usage: package-release.sh TARGET BINARY OUT_DIR}

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
test -n "$version" || { echo "no version in Cargo.toml" >&2; exit 1; }
test -f "$binary" || { echo "missing binary: $binary" >&2; exit 1; }

case $target in
  *-windows-*) exe=instinct.exe; ext=zip ;;
  *) exe=instinct; ext=tgz ;;
esac

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$out"
out=$(cd "$out" && pwd)
cp "$binary" "$stage/$exe"
cp LICENSE NOTICE "$stage/"
archive="$out/instinct-cli-$target-v$version.$ext"
rm -f "$archive"
if [ "$ext" = tgz ]; then
  chmod 755 "$stage/$exe"
  tar -C "$stage" -czf "$archive" "$exe" LICENSE NOTICE
else
  (cd "$stage" && 7z a -tzip -bso0 "$archive" "$exe" LICENSE NOTICE)
fi
echo "$archive"
