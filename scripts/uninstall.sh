#!/usr/bin/env bash
# Stops and removes the overthinking-canvas systemd service. It does not delete data:
# the database, the screenshots and the binary stay where they are.
set -euo pipefail

SERVICE="overthinking-canvas"
UNIT_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/$SERVICE.service"

if [[ ! -f "$UNIT_FILE" ]]; then
  echo "The service is not installed ($UNIT_FILE does not exist)."
  exit 0
fi

systemctl --user disable --now "$SERVICE.service" || true
rm -f "$UNIT_FILE"
systemctl --user daemon-reload

echo "Service removed. The data stays in storage/app/ and the binary in $HOME/.local/bin/$SERVICE."
echo "To remove the MCP from Claude Code: claude mcp remove --scope user $SERVICE"
