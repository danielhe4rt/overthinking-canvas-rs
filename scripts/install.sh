#!/usr/bin/env bash
# Compila o overthinking-canvas e instala o serviço systemd do usuário.
# Rode de novo depois de mudar o código: recompila e reinicia o serviço.
#
# Uso: scripts/install.sh [--dry-run]
#   --dry-run  mostra o que faria (comandos e a unit) sem executar nada.
set -euo pipefail

SERVICE="overthinking-canvas"
PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
PORT="${OVERTHINKING_CANVAS_PORT:-8090}"
CHROMIUM="${CHROMIUM_PATH:-/usr/bin/chromium}"
BIN="$HOME/.local/bin/$SERVICE"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
UNIT_FILE="$UNIT_DIR/$SERVICE.service"
URL="http://127.0.0.1:$PORT"

DRY_RUN=false
case "${1:-}" in
  --dry-run) DRY_RUN=true ;;
  "") ;;
  *) echo "uso: $0 [--dry-run]" >&2; exit 2 ;;
esac

say() { printf '==> %s\n' "$*"; }
fail() { printf 'erro: %s\n' "$*" >&2; exit 1; }

run() {
  if $DRY_RUN; then
    printf '+ %s\n' "$*"
  else
    "$@"
  fi
}

unit() {
  cat <<UNIT
[Unit]
Description=overthinking-canvas: canvases infinitos e MCP local
After=network.target

[Service]
Type=simple
WorkingDirectory=$PROJECT_DIR
Environment="APP_BASE_PATH=$PROJECT_DIR"
Environment=APP_ENV=production APP_DEBUG=false APP_URL=$URL SERVER_HOST=127.0.0.1 SERVER_PORT=$PORT CHROMIUM_PATH=$CHROMIUM
ExecStartPre=$BIN migrate --force
ExecStart=$BIN
Restart=on-failure
RestartSec=2

[Install]
WantedBy=default.target
UNIT
}

check_requirements() {
  command -v cargo >/dev/null || fail "cargo não encontrado. Instale o Rust (rustup)."
  command -v npm >/dev/null || fail "npm não encontrado. Instale o Node."
  command -v systemctl >/dev/null || fail "systemctl não encontrado: o serviço precisa do systemd."
  command -v curl >/dev/null || fail "curl não encontrado."
  [[ -x "$CHROMIUM" ]] || fail "Chromium não encontrado em $CHROMIUM. Instale ou defina CHROMIUM_PATH."
}

build() {
  say "Compilando o front (npm run build)"
  if [[ ! -d "$PROJECT_DIR/node_modules" ]]; then
    run npm --prefix "$PROJECT_DIR" ci
  fi
  run npm --prefix "$PROJECT_DIR" run build

  say "Compilando o binário (cargo build --release)"
  if $DRY_RUN; then
    printf '+ cargo build --release --manifest-path %s/Cargo.toml\n' "$PROJECT_DIR"
    printf '+ install -Dm755 <binário de release> %s\n' "$BIN"
    return
  fi

  local built
  built="$(cargo build --release --manifest-path "$PROJECT_DIR/Cargo.toml" --message-format=json-render-diagnostics \
    | grep -o "\"executable\":\"[^\"]*/$SERVICE\"" | tail -n1 | cut -d'"' -f4)"
  [[ -n "$built" && -x "$built" ]] || fail "não achei o binário de release depois do cargo build."
  install -Dm755 "$built" "$BIN"
  say "Binário em $BIN"
}

prepare_storage() {
  say "Preparando .env e o banco SQLite"
  run mkdir -p "$PROJECT_DIR/storage/app"
  run touch "$PROJECT_DIR/storage/app/database.sqlite"

  if [[ ! -f "$PROJECT_DIR/.env" ]]; then
    run cp "$PROJECT_DIR/.env.example" "$PROJECT_DIR/.env"
  fi
  if ! grep -Eqs '^APP_KEY=.+' "$PROJECT_DIR/.env"; then
    run env -C "$PROJECT_DIR" APP_BASE_PATH="$PROJECT_DIR" "$BIN" key:generate
  fi
}

install_unit() {
  local existed=false
  [[ -f "$UNIT_FILE" ]] && existed=true

  say "Escrevendo $UNIT_FILE"
  if $DRY_RUN; then
    unit
  else
    mkdir -p "$UNIT_DIR"
    unit > "$UNIT_FILE"
  fi

  run systemctl --user daemon-reload
  if $existed; then
    say "Reiniciando o serviço"
    run systemctl --user enable "$SERVICE.service"
    run systemctl --user restart "$SERVICE.service"
  else
    say "Habilitando e subindo o serviço"
    run systemctl --user enable --now "$SERVICE.service"
  fi
}

wait_until_up() {
  say "Esperando $URL/up responder"
  if $DRY_RUN; then
    printf '+ curl %s/up (até 30 s)\n' "$URL"
    return
  fi

  for _ in $(seq 1 30); do
    if [[ "$(curl -s -o /dev/null -w '%{http_code}' "$URL/up")" == "200" ]]; then
      say "No ar em $URL"
      return
    fi
    sleep 1
  done

  fail "o serviço não respondeu em 30 s. Veja: journalctl --user -u $SERVICE -n 50"
}

check_requirements
build
prepare_storage
install_unit
wait_until_up

cat <<DONE

Pronto. Pra registrar o MCP no Claude Code, rode uma vez:

  claude mcp add --transport http --scope user $SERVICE $URL/api/mcp

Status: systemctl --user status $SERVICE
Logs:   journalctl --user -u $SERVICE -f
DONE
