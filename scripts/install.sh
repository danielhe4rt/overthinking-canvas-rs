#!/usr/bin/env bash
# Builds overthinking-canvas and installs the systemd user service.
# Run it again after you change the code: it rebuilds and restarts the service.
#
# Usage: scripts/install.sh [--dry-run]
#   --dry-run  shows what it would do (commands and the unit) and runs nothing.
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
  *) echo "usage: $0 [--dry-run]" >&2; exit 2 ;;
esac

say() { printf '==> %s\n' "$*"; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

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
Description=overthinking-canvas: infinite canvases and local MCP
After=network.target

[Service]
Type=simple
WorkingDirectory=$PROJECT_DIR
Environment="APP_BASE_PATH=$PROJECT_DIR"
Environment=APP_ENV=production APP_DEBUG=false APP_URL=$URL SERVER_HOST=127.0.0.1 SERVER_PORT=$PORT CHROMIUM_PATH=$CHROMIUM
ExecStartPre=$BIN migrate --force
ExecStartPre=$BIN accounts:ensure
ExecStart=$BIN
Restart=on-failure
RestartSec=2

[Install]
WantedBy=default.target
UNIT
}

check_requirements() {
  command -v cargo >/dev/null || fail "cargo not found. Install Rust (rustup)."
  command -v npm >/dev/null || fail "npm not found. Install Node."
  command -v systemctl >/dev/null || fail "systemctl not found: the service needs systemd."
  command -v curl >/dev/null || fail "curl not found."
  [[ -x "$CHROMIUM" ]] || fail "Chromium not found at $CHROMIUM. Install it or set CHROMIUM_PATH."
}

build() {
  say "Building the frontend (npm run build)"
  if [[ ! -d "$PROJECT_DIR/node_modules" ]]; then
    run npm --prefix "$PROJECT_DIR" ci
  fi
  run npm --prefix "$PROJECT_DIR" run build

  say "Building the binary (cargo build --release)"
  if $DRY_RUN; then
    printf '+ cargo build --release --manifest-path %s/Cargo.toml\n' "$PROJECT_DIR"
    printf '+ install -Dm755 <release binary> %s\n' "$BIN"
    return
  fi

  local built
  built="$(cargo build --release --manifest-path "$PROJECT_DIR/Cargo.toml" --message-format=json-render-diagnostics \
    | grep -o "\"executable\":\"[^\"]*/$SERVICE\"" | tail -n1 | cut -d'"' -f4)"
  [[ -n "$built" && -x "$built" ]] || fail "release binary not found after cargo build."
  install -Dm755 "$built" "$BIN"
  say "Binary at $BIN"
}

prepare_storage() {
  say "Preparing .env and the SQLite database"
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

  say "Writing $UNIT_FILE"
  if $DRY_RUN; then
    unit
  else
    mkdir -p "$UNIT_DIR"
    unit > "$UNIT_FILE"
  fi

  run systemctl --user daemon-reload
  if $existed; then
    say "Restarting the service"
    run systemctl --user enable "$SERVICE.service"
    run systemctl --user restart "$SERVICE.service"
  else
    say "Enabling and starting the service"
    run systemctl --user enable --now "$SERVICE.service"
  fi
}

wait_until_up() {
  say "Waiting for $URL/up to respond"
  if $DRY_RUN; then
    printf '+ curl %s/up (up to 30 s)\n' "$URL"
    return
  fi

  for _ in $(seq 1 30); do
    if [[ "$(curl -s -o /dev/null -w '%{http_code}' "$URL/up")" == "200" ]]; then
      say "Up at $URL"
      return
    fi
    sleep 1
  done

  fail "the service did not respond in 30 s. See: journalctl --user -u $SERVICE -n 50"
}

check_requirements
build
prepare_storage
install_unit
wait_until_up

cat <<DONE

Done. To register the MCP in Claude Code, run once:

  claude mcp add --transport http --scope user $SERVICE $URL/api/mcp

Status: systemctl --user status $SERVICE
Logs:   journalctl --user -u $SERVICE -f
DONE
