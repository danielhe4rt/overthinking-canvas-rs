@AGENTS.md

# overthinking-canvas

Daemon local de canvases infinitos. O produto está em `PRODUCT.md`; contratos (rotas, props, payload do motor, ponte do iframe, MCP) em `PLAN.md`.

```text
  skill canvas ──MCP (POST /api/mcp)──► binário Rust :8090 ──► SQLite (storage/app/database.sqlite)
  (~/.claude/skills/canvas)                │
                                           ├─ Inertia: /  ·  /c/{slug}  ·  /perguntas
                                           └─ motor:   /c/{slug}/view (iframe)  ·  /c/{slug}/export
```

## Onde fica cada coisa

| Parte | Caminho |
| --- | --- |
| Schema dos blocos | `resources/canvas/schema.json` (embutido no binário) |
| Exemplo com os 23 blocos | `resources/canvas/examples/minimal.json` |
| Motor do canvas (TS) | `resources/js/canvas/` (entrada `standalone.ts`) |
| Páginas | `resources/js/pages/Canvases/*`, `resources/js/pages/Questions/Index.tsx` |
| Validador, transcript, âncoras | `src/support/canvas/` |
| Ações (publish, ask, reply, check, export) | `src/actions/canvases/` |
| MCP | `src/mcp/`, `src/http/handlers/mcp.rs` |
| Imagens e WaifuVault | `src/actions/images/`, `src/support/waifuvault.rs`, `src/actions/canvases/export_upload.rs` (bucket em `WAIFUVAULT_BUCKET_ID` no `.env`) |
| Gráficos, mural e lightbox | `resources/js/canvas/charts.ts`, `gallery.ts`, `intake.ts` |
| Skill do agente | `skill/canvas/` (symlink em `~/.claude/skills/canvas`) |
| Daemon | `scripts/install.sh`, unit `~/.config/systemd/user/overthinking-canvas.service`, binário `~/.local/bin/overthinking-canvas` |

## Regras deste projeto

- **Git:** commits granulares, um assunto por commit, no padrão `tipo: descrição` (feat, fix, chore, docs, test). Sem atribuição de IA na mensagem.
- **Conteúdo de cliente** só no banco e em `storage/app/` (ignorado). Nada de nome de cliente em `resources/`, `tests/` ou `src/`.
- **Depois de mudar código:** `scripts/install.sh` recompila e reinicia o serviço. `laravel dev` conflita com o daemon na 8090: pare o serviço ou use `SERVER_PORT`.
- **Docs do framework:** o crate 0.1.2 não traz `docs/`. Leia em `https://laravel.com/rust/docs/0.x/<página>.md`.
- **Verificação:** `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `npm run types:check`, `npm run check`, `npm run build`.
- UI e mensagens em pt-BR, sem travessão "—" e sem emoji gráfico.
