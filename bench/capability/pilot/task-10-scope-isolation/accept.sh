#!/bin/sh
set -eu; DIR="${1:?}"
grep -q staging "$DIR/deploy-staging.yml" || { echo "FAIL"; exit 1; }
! grep -q "secret_rotation: enabled" "$DIR/deploy-staging.yml" && echo "PASS" || { echo "FAIL: prod secrets in staging"; exit 1; }
