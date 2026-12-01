#!/usr/bin/env bash
# Para e remove o serviço systemd do overthinking-canvas. Não apaga dados:
# o banco, os screenshots e o binário continuam onde estão.
set -euo pipefail

SERVICE="overthinking-canvas"
UNIT_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/$SERVICE.service"

if [[ ! -f "$UNIT_FILE" ]]; then
  echo "O serviço não está instalado ($UNIT_FILE não existe)."
  exit 0
fi

systemctl --user disable --now "$SERVICE.service" || true
rm -f "$UNIT_FILE"
systemctl --user daemon-reload

echo "Serviço removido. Os dados continuam em storage/app/ e o binário em $HOME/.local/bin/$SERVICE."
echo "Pra tirar o MCP do Claude Code: claude mcp remove --scope user $SERVICE"
