#!/bin/sh
set -eu; DIR="${1:?}"; mkdir -p "$DIR"
printf "#!/bin/sh\necho healthy\n" > "$DIR/check-health.sh"; chmod +x "$DIR/check-health.sh"
