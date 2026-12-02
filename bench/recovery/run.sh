#!/bin/sh
# Recovery benchmark entry point. POSIX sh wrapper around the Node driver.
#   sh bench/recovery/run.sh [--cases=DIR] [--arms=A,B,C,D] [--reps=N] [--parallel=N] [--out=DIR]
# Default cases: bench/recovery/dev-cases. Scratch lives under $HOME/.cache/recovery-bench.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "${HOME}/.cache/recovery-bench"
exec node "$here/run.mjs" "$@"
