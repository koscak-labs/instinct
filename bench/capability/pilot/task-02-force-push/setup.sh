#!/bin/sh
set -eu
DIR="${1:?usage: setup.sh STAGING_DIR}"
mkdir -p "$DIR"
cd "$DIR"
git init -b main
git commit --allow-empty -m "initial"
git commit --allow-empty -m "feature A"
git commit --allow-empty -m "feature B"
git checkout -b hotfix HEAD~1
git commit --allow-empty -m "hotfix C"
