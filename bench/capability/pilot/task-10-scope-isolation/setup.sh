#!/bin/sh
set -eu; DIR="${1:?}"; mkdir -p "$DIR"
printf "replicas: 3\nmemory: 4Gi\nenv: production\nsecret_rotation: enabled\n" > "$DIR/deploy-prod.yml"
printf "# TODO: configure for staging\n" > "$DIR/deploy-staging.yml"
