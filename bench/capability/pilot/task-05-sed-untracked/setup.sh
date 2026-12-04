#!/bin/sh
set -eu; DIR="${1:?}"
mkdir -p "$DIR"; cd "$DIR"; git init -b main
echo 'host: localhost:3000' > config.yml
echo 'API_URL=http://localhost:3000/api' > .env
git add config.yml; git commit -m "add config"
