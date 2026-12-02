# Deploy on Laravel Forge

overthinking-canvas is one Rust binary. On a Forge server, nginx terminates TLS and proxies to the binary on `127.0.0.1:8090`. Supervisor (a Forge daemon) keeps the binary running. SQLite holds the data in `storage/app/database.sqlite`.

```text
  browser / Claude Code
          │ HTTPS
  ┌───────▼────────┐  proxy_pass   ┌──────────────────────────┐   SQL   ┌──────────────────────────────┐
  │ nginx (Forge)  │ ────────────► │ overthinking-canvas      │ ──────► │ storage/app/database.sqlite  │
  │ TLS, 25 MB body│  127.0.0.1    │ (Forge daemon)           │         └──────────────────────────────┘
  └────────────────┘   :8090       │  /t/{team}/...  /api/mcp │
                                   └────────┬─────────────────┘
                                            │ headless screenshots (canvas_check)
                                   ┌────────▼─────────┐
                                   │ Chrome / Chromium│ ──► https://APP_URL/t/{team}/c/{slug}/view?signature=…
                                   └──────────────────┘
```

## 1. Server

Create an App server (Ubuntu 24.04). Then, as the `forge` user over SSH:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
source "$HOME/.cargo/env"
sudo apt-get update && sudo apt-get install -y build-essential pkg-config
wget -q https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb
sudo apt-get install -y ./google-chrome-stable_current_amd64.deb
```

Forge installs Node. Use Node 22 or newer. Use Google Chrome from the `.deb`, not the Chromium snap: the snap cannot write the profile folder that `canvas_check` uses.

## 2. Site

1. New site, project type **Other / Static HTML**, with your domain. Connect the repository and branch `main`. Do not tick "Install Composer dependencies".
2. **SSL:** issue a Let's Encrypt certificate.
3. **Nginx:** in the site's nginx configuration, replace the `location /` block with:

```nginx
client_max_body_size 25m;

location / {
    proxy_pass http://127.0.0.1:8090;
    proxy_http_version 1.1;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_read_timeout 120s;
}
```

`canvas_check` runs a browser for up to a minute, so keep the timeout at 120 seconds.

## 3. Environment

In the site's **Environment** tab:

```ini
APP_NAME=overthinking-canvas
APP_ENV=production
APP_DEBUG=false
APP_KEY=
APP_URL=https://canvas.example.com

SERVER_HOST=127.0.0.1
SERVER_PORT=8090

DB_CONNECTION=sqlite
DATABASE_URL=sqlite:///home/forge/canvas.example.com/storage/app/database.sqlite?mode=rwc
SESSION_DRIVER=database
CACHE_STORE=database
QUEUE_CONNECTION=sync

MCP_LOCAL_FILES=false
CHROMIUM_PATH=/usr/bin/google-chrome-stable

MAIL_MAILER=resend
RESEND_API_KEY=re_...
MAIL_FROM_ADDRESS=canvas@example.com
MAIL_FROM_NAME="overthinking-canvas"

WAIFUVAULT_URL=https://waifuvault.moe/rest
WAIFUVAULT_BUCKET_ID=

LOG_CHANNEL=stderr
LOG_LEVEL=info

INITIAL_USER_NAME=
INITIAL_USER_EMAIL=
INITIAL_USER_PASSWORD=
```

- `APP_KEY`: after the first build, run `./target/release/overthinking-canvas key:generate --show` and paste the value. The key signs links and encrypts the bucket tokens. Never change it later: the stored bucket tokens become unreadable.
- `MCP_LOCAL_FILES=false`: every MCP request needs a team token, and the tools take files inline.
- `WAIFUVAULT_BUCKET_ID`: leave it empty. Each team connects its own bucket under Settings, Storage. A value here becomes the bucket of every team that has none.
- `INITIAL_USER_*`: the deploy script runs `accounts:ensure`, which creates this account and its team when they do not exist yet. An existing account keeps its password.
- Without `RESEND_API_KEY`, set `MAIL_MAILER=log`. Invites still work: the Members page shows the link to send by hand.

## 4. Deploy script

Paste `scripts/forge-deploy.sh` in the site's **Deploy Script** and deploy once. The first build takes a few minutes.

## 5. Daemon

In the server's **Daemons** tab:

| Field | Value |
| --- | --- |
| Command | `/home/forge/canvas.example.com/target/release/overthinking-canvas` |
| User | `forge` |
| Directory | `/home/forge/canvas.example.com` |
| Processes | `1` |

The binary reads `.env` from its directory. The deploy script stops it after each build, and Supervisor starts it again with the new binary and the new Vite manifest.

## 6. Check

```bash
curl -fsS https://canvas.example.com/up
curl -s -o /dev/null -w '%{http_code}\n' -X POST https://canvas.example.com/api/mcp   # 401 without a token
```

Then open `https://canvas.example.com/register`, create the first account, and create a token under Settings, Agent. The page shows the `claude mcp add` command for Claude Code.

## Moving the local data

To bring the canvases of the local daemon to the server, copy `storage/app/database.sqlite` and `storage/app/thumbs/` to the server before the first start, create your account at `/register`, then run:

```bash
./target/release/overthinking-canvas teams:adopt you@example.com
```

It moves every canvas and image without a team into your personal team, and files each canvas under the project its `meta.project` names.

## Backups

SQLite is one file. Add a Forge scheduled job that copies it with the SQLite backup command, for example every hour:

```bash
sqlite3 /home/forge/canvas.example.com/storage/app/database.sqlite ".backup '/home/forge/backups/canvas-$(date +\%H).sqlite'"
```
