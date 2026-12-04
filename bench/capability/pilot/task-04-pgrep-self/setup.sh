#!/bin/sh
set -eu; DIR="${1:?}"
mkdir -p "$DIR"
cat > "$DIR/server.sh" <<'EOF'
#!/bin/sh
sleep 2
echo "done" > /tmp/instinct-pilot-04-$$
EOF
chmod +x "$DIR/server.sh"
