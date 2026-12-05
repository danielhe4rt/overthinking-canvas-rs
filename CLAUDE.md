@AGENTS.md

# overthinking-canvas

A local daemon for infinite canvases. The product is in `PRODUCT.md`; the specs of each feature are in `docs/specs/`; the contracts (routes, props, engine payload, iframe bridge, MCP) are in `PLAN.md`.

```text
  canvas skill ──MCP (POST /api/mcp)──► Rust binary :8090 ──► SQLite (storage/app/database.sqlite)
  (~/.claude/skills/canvas)                │
                                           ├─ Inertia: /  ·  /c/{slug}  ·  /questions
                                           └─ engine:  /c/{slug}/view (iframe)  ·  /c/{slug}/export
```

## Where things live

| Part | Path |
| --- | --- |
| Block schema | `resources/canvas/schema.json` (embedded in the binary) |
| Example with all 31 blocks | `resources/canvas/examples/minimal.json` |
| Canvas engine (TS) | `resources/js/canvas/` (entry `standalone.ts`) |
| Pages | `resources/js/pages/Canvases/*`, `resources/js/pages/Questions/Index.tsx` |
| Validator, transcript, anchors | `src/support/canvas/` |
| Actions (publish, ask, reply, check, export) | `src/actions/canvases/` |
| MCP | `src/mcp/`, `src/http/handlers/mcp.rs` |
| Images and WaifuVault | `src/actions/images/`, `src/support/waifuvault.rs`, `src/actions/canvases/export_upload.rs` (bucket in `WAIFUVAULT_BUCKET_ID` in `.env`) |
| Diagram layout (dagre) for `flow` and `entities` | `resources/js/canvas/graph.ts` |
| Charts, image board and lightbox | `resources/js/canvas/charts.ts`, `gallery.ts`, `intake.ts` |
| Agent lab (score, diff, screen, history) | `resources/js/canvas/lab.ts`, `labview.ts`, `src/support/canvas/labs.rs`, `src/actions/canvases/labs.rs` |
| Spec review (parser, checks, decisions, freezes, timeline) | `src/support/specs/` (folder dates and History in `dates.rs`), `src/actions/specs/` (decision log in `decisions.rs`, events in `timeline.rs`), `src/mcp/specs.rs`, `resources/js/pages/Specs/`, `resources/js/components/specs/` (`Timeline.tsx`), `resources/js/lib/specs.ts`; the format is `docs/specs/README.md` |
| Agent skill | `skill/canvas/` (symlink at `~/.claude/skills/canvas`) |
| Daemon | `scripts/install.sh`, unit `~/.config/systemd/user/overthinking-canvas.service`, binary `~/.local/bin/overthinking-canvas` |

## Project rules

- **Git:** granular commits, one subject per commit, in the `type: description` format (feat, fix, chore, docs, test). No AI attribution in the message.
- **Client content** only in the database and in `storage/app/` (ignored). No client names in `resources/`, `tests/` or `src/`.
- **After you change code:** `scripts/install.sh` rebuilds and restarts the service. `laravel dev` conflicts with the daemon on 8090: stop the service or use `SERVER_PORT`.
- **Framework docs:** the 0.1.2 crate does not ship `docs/`. Read them at `https://laravel.com/rust/docs/0.x/<page>.md`.
- **Verification:** `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `npm run types:check`, `npm run check`, `npm test`, `npm run build`.
- UI and messages in English, no em dash, no emoji.
