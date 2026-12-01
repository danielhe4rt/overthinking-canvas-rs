# overthinking-canvas

Um daemon local que guarda os canvases infinitos que o agente gera. O agente manda um `canvas.json` pelo MCP, o servidor valida, grava como versão nova e serve no navegador. Eu abro, navego e pergunto em cima do item que me gerou a dúvida.

Um binário Rust (Laravel for Rust + Inertia + React), SQLite, porta 8090. O porquê está em `PRODUCT.md` e os contratos em `PLAN.md`.

```text
  Claude Code (skill canvas) ── POST /api/mcp ──► overthinking-canvas :8090 ──► SQLite
                                                       │
                                     navegador ◄───────┘  /  ·  /c/{slug}  ·  /perguntas
```

## Instalar

Precisa de `cargo`, `npm`, `systemd` e do Chromium em `/usr/bin/chromium` (ou `CHROMIUM_PATH`).

```sh
scripts/install.sh
```

O script compila o front e o binário de release, copia o binário pra `~/.local/bin/overthinking-canvas`, cria o `.env` e o banco se faltarem, escreve a unit `~/.config/systemd/user/overthinking-canvas.service` e sobe o serviço. Ele espera `http://127.0.0.1:8090/up` responder. O serviço sobe sozinho a cada login.

Pra ver o que ele faria sem mudar nada: `scripts/install.sh --dry-run`.

Abra em `http://127.0.0.1:8090`. Use o `127.0.0.1`: em produção o servidor só responde pro host do `APP_URL`.

## Registrar o MCP

Uma vez só:

```sh
claude mcp add --transport http --scope user overthinking-canvas http://127.0.0.1:8090/api/mcp
```

Ferramentas: `canvas_catalog`, `canvas_validate`, `canvas_publish`, `canvas_list`, `canvas_get`, `canvas_questions`, `canvas_answer`, `canvas_check` e `canvas_export`.

## Atualizar depois de mudar o código

Rode `scripts/install.sh` de novo. Ele recompila, troca o binário, roda as migrations e reinicia o serviço.

## Onde ficam os dados

Tudo em `storage/app/`, que o git ignora:

| O quê | Onde |
| --- | --- |
| Banco (canvases, versões, perguntas, respostas) | `storage/app/database.sqlite` |
| Screenshots do `canvas_check` | `storage/app/checks/{slug}/v{n}/` |
| Miniaturas da lista | `storage/app/thumbs/{slug}.png` |
| HTML exportado | `storage/app/exports/` |

## Serviço

```sh
systemctl --user status overthinking-canvas
journalctl --user -u overthinking-canvas -f
scripts/uninstall.sh
```

O `uninstall.sh` para e remove o serviço. Os dados e o binário ficam.

## Desenvolvimento

```sh
laravel dev                      # servidor e Vite com recarga
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
npm run types:check
```

O `laravel dev` também quer a porta 8090, que é a do daemon. Pare o daemon antes (`systemctl --user stop overthinking-canvas`) ou suba o dev em outra porta, como `SERVER_PORT=8091 APP_URL=http://127.0.0.1:8091 laravel dev`. O `APP_URL` precisa acompanhar a porta: é o endereço que o `canvas_check` abre no Chromium.
