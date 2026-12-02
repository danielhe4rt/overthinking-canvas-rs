#!/usr/bin/env bash
# The Forge deployment script for overthinking-canvas. Paste it in the site's "Deploy Script".
# It builds the frontend and the binary, runs the migrations, then stops the daemon so
# Supervisor starts it again with the new binary and the new Vite manifest.
set -euo pipefail

SITE_DIR="${FORGE_SITE_PATH:-$(pwd)}"
BIN="$SITE_DIR/target/release/overthinking-canvas"

cd "$SITE_DIR"
git pull origin "${FORGE_SITE_BRANCH:-main}"

source "$HOME/.cargo/env"

npm ci
npm run build
cargo build --release --locked

mkdir -p storage/app
"$BIN" migrate --force
"$BIN" accounts:ensure

if pgrep -f "$BIN" >/dev/null; then
  pkill -TERM -f "$BIN"
  echo "Daemon stopped. Supervisor starts it again with the new build."
fi
