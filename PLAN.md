# overthinking-canvas: plano de implementação

> Estado em 01/12/2026: etapas 1, 2 e 3 concluídas. Fonte da verdade pra quem implementa. O produto está em `PRODUCT.md`. Este arquivo define **contratos**: rotas, props, payloads, mensagens e quem é dono de qual arquivo. Se um contrato precisar mudar, avise no relatório final em vez de mudar sozinho.

---

## 1. Arquitetura

```text
  ┌──────────────────────┐  MCP (JSON-RPC sobre HTTP)   ┌─────────────────────────────────────────────┐
  │ Claude Code          │ ───────────────────────────► │ overthinking-canvas  (binário Rust, :8090)  │
  │ skill canvas         │   POST /api/mcp               │                                             │
  │ (~/.claude/skills/)  │ ◄─────────────────────────── │  src/http/handlers/mcp.rs                   │
  └──────────────────────┘   ok · erros · caminhos       │        │                                    │
                                                        │        ▼                                    │
                                                        │  src/actions/canvases/  publish · ask ·     │
                                                        │                         reply · check       │
                                                        │        │                                    │
                                                        │        ▼  SQLite (storage/app/database.sqlite)
                                                        │  canvases · canvas_versions · questions ·   │
                                                        │  replies                                    │
                                                        │                                             │
                                                        │  Inertia (React):  /  ·  /c/{slug}  ·       │
                                                        │                    /perguntas               │
                                                        │  HTML do motor:    /c/{slug}/view           │
                                                        │                    /c/{slug}/export         │
                                                        └──────────────┬──────────────────────────────┘
                                                                       │ systemd --user (sobe no login)
                                                                       ▼
                                                              http://127.0.0.1:8090
```

```text
  O motor do canvas roda no navegador, dentro de um iframe:

  ┌──────────── /c/{slug}  (página Inertia: Canvases/Show) ───────────────────────┐
  │ ┌──────────────────────────────────────────────────┐ ┌──────────────────────┐ │
  │ │ <iframe src="/c/{slug}/view?v=N&embed=1">        │ │ painel lateral       │ │
  │ │                                                  │ │  Perguntas · Versões │ │
  │ │  resources/js/canvas/standalone.ts               │ │                      │ │
  │ │  lê #canvas-payload → renderCanvas → mountCanvas │ │                      │ │
  │ │                                                  │ │                      │ │
  │ │        postMessage  ◄────────────────────────────┼─┤ badges · focus       │ │
  │ │        postMessage  ─────────────────────────────┼─► ready · ask · open   │ │
  │ └──────────────────────────────────────────────────┘ └──────────────────────┘ │
  └───────────────────────────────────────────────────────────────────────────────┘
```

O iframe isola o CSS do canvas do Tailwind (o preflight quebraria o visual). O `/view` e o `/export` usam o **mesmo motor**: o que eu vejo é o que eu exporto.

---

## 2. Quem é dono de quê

Agentes em paralelo editam a mesma pasta, sem git. **Só edite arquivos da sua linha.** Precisa de algo fora dela? Escreva no relatório final.

| Dono | Arquivos |
| --- | --- |
| **A · backend** | `Cargo.toml`, `.env`, `.env.example`, `src/**` (menos `src/http/handlers/mcp.rs` e `src/actions/canvases/check.rs`), `database/**`, `tests/**` (menos `tests/mcp.rs` e `tests/check.rs`), `resources/views/canvas.html` |
| **B · motor** | `resources/js/canvas/**`, `resources/canvas/examples/**`, `vite.config.ts`. **Único que roda `npm run build` na etapa 1.** |
| **C · páginas** | `resources/js/pages/**`, `resources/js/components/**`, `resources/js/layouts/**`, `resources/js/types/**`, `resources/js/app.tsx`, `resources/css/app.css`, `resources/views/app.html`, `resources/js/welcome/**`, `resources/images/**` |
| **D · skill** | `~/.claude/skills/canvas/SKILL.md`, `~/.claude/skills/canvas/references/**`. **Não apague** `shell/`, `scripts/` nem `schema.json` da skill. |
| **E · MCP e daemon** (etapa 2) | `src/http/handlers/mcp.rs`, `src/actions/canvases/check.rs`, `tests/mcp.rs`, `tests/check.rs`, `scripts/**`, `README.md`; mais as linhas de registro em `src/routes/api.rs` e nos `mod.rs` |
| **eu · integração** (etapa 3) | todo o resto, `PLAN.md`, `CLAUDE.md`, `AGENTS.md` |

`resources/canvas/schema.json` é de **leitura** pra todos. Ele já foi copiado da skill. Só a etapa 3 mexe nele.

---

## 3. Contratos

### 3.1 Identidade do canvas

- `slug` do canvas = `"{meta.date}-{meta.slug}"`, por exemplo `2026-12-01-daily-standup`. É a chave de rota (`#[model(route_key = "slug")]`) e o nome que o MCP usa.
- Publicar um documento com o mesmo `meta.date` e `meta.slug` cria uma **versão nova** do mesmo canvas. Não existe "sobrescrever".
- As versões são numeradas a partir de 1 (`canvas_versions.number`), e `canvases.current_version` aponta pra última.

### 3.2 Banco (SQLite, `storage/app/database.sqlite`)

```text
  canvases                         canvas_versions                   questions                       replies
  ────────                         ───────────────                   ─────────                       ───────
  id                               id                                id                              id
  slug  (unique)                   canvas_id → canvases (cascade)    canvas_id → canvases (cascade)  question_id → questions (cascade)
  title                            number   unique(canvas_id,number) version_number                  author   'me' | 'agent'
  summary                          document      json                anchor        JSON pointer      body     text
  date        'YYYY-MM-DD'         transcript    json  nullable      frame_id      id do quadro      version_number  nullable
  kind        nullable             warnings      json  [string]      label         texto curto       created_at · updated_at
  project     nullable             changes       json  {added,       item          json (snapshot)
  tags        json [string]                      removed,changed}    body          text
  people      json [{id,name,      note          nullable            status  'open'|'answered'|'resolved'
               color}]             author   'me' | 'agent'           created_at · updated_at
  frame_count                      created_at · updated_at
  action_count
  has_transcript  bool
  current_version
  thumb_path  nullable
  created_at · updated_at
```

- `changes` compara os quadros por `id` com a versão anterior: `added`, `removed`, `changed` (JSON diferente). Na v1, todos os quadros entram em `added`.
- `label` da pergunta: o que o cliente mandou ou, se vier vazio, o primeiro texto não vazio do item entre `title`, `text`, `label`, `name`, `quote`, `what`. Sem markdown e com no máximo 120 caracteres. Se nada servir, usa o título do quadro.
- `item` guarda o snapshot do JSON apontado por `anchor` na versão em que eu perguntei. Assim o agente tem o contexto mesmo se o item sumir depois.

### 3.3 Âncoras (o "item clicado")

A âncora é um **JSON Pointer** (RFC 6901) pro documento da versão:

| Clique em | Âncora |
| --- | --- |
| quadro | `/frames/3` |
| bloco | `/frames/3/body/1` |
| bloco dentro de `columns` | `/frames/3/body/0/columns/1/2` |
| item de um bloco | `/frames/3/body/1/items/2` (ou `events/4`, `owners/0`, `steps/1`, `groups/2`, `rows/5`…) |

Regras:

- O backend **rejeita** uma âncora que não resolve com `serde_json::Value::pointer` no documento daquela versão (422).
- O `frame_id` vem de `document.frames[i].id`.
- **Localizar numa outra versão M:** a pergunta "aparece" em M quando `M.pointer(anchor)` existe **e** `M.frames[i].id == frame_id`. Senão ela fica fora desta versão: continua na lista e aparece na versão em que foi feita.

### 3.4 Payload do motor (backend → motor)

`GET /c/{slug}/view` e `GET /c/{slug}/export` entregam um HTML com:

```html
<script type="application/json" id="canvas-payload">{ ...payload... }</script>
```

```json
{
  "slug": "2026-12-01-daily-standup",
  "version": 2,
  "latest": 3,
  "embed": true,
  "document": { "meta": { "slug": "daily-standup", "title": "...", "date": "2026-12-01" }, "frames": [] },
  "transcript": [ { "t": "00:06:50", "lines": [ ["daniel", "fala"], ["", "[trecho omitido]"] ] } ],
  "badges": { "/frames/2/body/1/items/0": 2 }
}
```

- `transcript` é `null` quando não existe. O formato é o do antigo `build.mjs` (`loadTranscript`), já com `aliases` e `redact` aplicados.
- `badges` conta as perguntas de cada âncora que aparece nesta versão. No `/export` ele é sempre `{}`.
- O JSON precisa sobreviver a `</script>` dentro de strings: escape `<` como `<`.

O HTML completo:

```html
<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <meta name="theme-color" content="#f3efe6">
  <title>{meta.title}</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700;800&family=Caveat:wght@600;700&family=JetBrains+Mono:wght@400;600&display=swap">
  <!-- /view:   {{ vite("resources/js/canvas/standalone.ts") }}  (dev e prod) -->
  <!-- /export: <style>{css do manifest}</style>                             -->
</head>
<body>
  <script type="application/json" id="canvas-payload">…</script>
  <!-- /export: <script type="module">{js do manifest}</script> -->
</body>
</html>
```

O `/export` lê `public/build/manifest.json`, acha a entrada `resources/js/canvas/standalone.ts` e embute o `file` e cada `css[]`. Se o manifest ou a entrada não existir, responde 503 com "Rode `npm run build`.". **O motor garante que essa entrada sai em um chunk só, sem `imports`.**

### 3.5 Motor (`resources/js/canvas/`)

| Arquivo | Papel |
| --- | --- |
| `blocks.js` | Renderers de string, vindos da skill (`shell/blocks.js`), com `data-anchor` em quadros, blocos e itens. |
| `render.js` | `renderCanvas(document, { transcript }) → { html, data, warnings }`. É o que o `build.mjs` fazia, sem arquivo e sem validação. |
| `ui.js` | O `shell/ui.html` como template. |
| `runtime.js` | `mountCanvas(root, { data, transcript, embed, badges, onAsk, onOpen }) → { focus(anchor), setBadges(map), destroy() }`. É o `shell/runtime.js` sem estado global. |
| `canvas.css` | O `shell/canvas.css` mais o CSS de âncora, badge e botão "perguntar". |
| `bridge.js` | A ponte de `postMessage` (3.6). |
| `standalone.ts` | A entrada do Vite: lê `#canvas-payload`, renderiza, monta e liga a ponte quando `embed` é `true`. |

Ganchos que o `runtime` mantém:

- `#<frameId>` abre focado, `#lista` abre em modo leitura e `#thumb` esconde a UI.
- `localStorage` por `slug`.
- `data-booted="1"` no `<html>` quando terminou.
- `window.__canvas = { …, report() }`.

**Relatório de checagem:** com `?check=1` na URL, depois do boot o motor grava `JSON.stringify(report())` em `document.documentElement.dataset.report`.

```json
{
  "booted": true,
  "viewport": { "w": 1600, "h": 1000 },
  "frames": 15,
  "overview_zoom": 0.21,
  "aspect": 1.58,
  "overlaps": [["hero", "quinta"]],
  "overflow": [{ "frame": "riscos", "anchor": "/frames/11/body/0", "scroll": 920, "client": 880 }],
  "cut_labels": [{ "label": "bloqueia", "from": "fila", "to": "acoes", "frame": "mensagem" }],
  "warnings": ["owner \"ana\" não existe em people"]
}
```

### 3.6 Ponte iframe ↔ página

Toda mensagem é `{ source, type, ... }`, e quem recebe confere `event.origin === location.origin`.

| De → para | `source` | `type` | Campos |
| --- | --- | --- | --- |
| motor → página | `oc-canvas` | `ready` | `slug`, `version` |
| motor → página | `oc-canvas` | `ask` | `anchor`, `label`, `frame_id` |
| motor → página | `oc-canvas` | `open` | `anchor` (clicou no badge) |
| página → motor | `oc-host` | `badges` | `badges: {anchor: n}` |
| página → motor | `oc-host` | `focus` | `anchor` (voa até o quadro e pisca o item) |

No `embed`, passar o mouse num elemento com `data-anchor` (o mais interno debaixo do cursor) mostra contorno e uma pílula **"perguntar"**. `Alt+clique` faz o mesmo. Nada disso pode atrapalhar o arrastar, os checkboxes ou os links.

### 3.7 Rotas web (Inertia, grupo `web`)

| Método e caminho | Handler | Resposta |
| --- | --- | --- |
| `GET /` | `canvases::index` | `Canvases/Index` |
| `GET /c/{canvas}` `?v=N&q=ID` | `canvases::show` | `Canvases/Show` (404 se a versão não existe) |
| `GET /c/{canvas}/view` `?v=N&embed=1` | `canvas_views::show` | HTML do motor (3.4) |
| `GET /c/{canvas}/export` `?v=N` | `canvas_exports::show` | HTML autocontido |
| `GET /c/{canvas}/thumb.png` | `canvas_thumbnails::show` | PNG ou 404 |
| `GET /perguntas` | `questions::index` | `Questions/Index` |
| `POST /c/{canvas}/questions` | `questions::store` | redirect back |
| `POST /questions/{question}/replies` | `question_replies::store` | redirect back (autor `me`) |
| `POST /questions/{question}/resolution` | `question_resolutions::store` | redirect back (`resolved`) |
| `DELETE /questions/{question}/resolution` | `question_resolutions::destroy` | redirect back (`open`) |
| `POST /api/mcp` | `mcp::store` (etapa 2) | JSON-RPC |

Validação de `POST /c/{canvas}/questions`: `version` (int, existe), `anchor` (resolve, 3.3), `body` (obrigatório, até 4000), `label` (opcional, até 200). `#[validate(anyone)]`: é local, sem login.

### 3.8 Props Inertia

```ts
type CanvasSummary = {
  slug: string; title: string; summary: string; date: string;
  kind: string | null; project: string | null; tags: string[];
  people: { id: string; name: string; color: string }[];
  frame_count: number; action_count: number; has_transcript: boolean;
  current_version: number; open_questions: number;
  thumb_url: string | null; updated_at: string;
};

type Reply = { id: number; author: 'me' | 'agent'; body: string; version_number: number | null; created_at: string };

type Question = {
  id: number; version_number: number; anchor: string; frame_id: string; label: string;
  body: string; status: 'open' | 'answered' | 'resolved'; created_at: string;
  located: boolean;          // aparece na versão aberta (3.3)
  replies: Reply[];
};

type Version = {
  number: number; note: string | null; author: 'me' | 'agent'; created_at: string;
  warnings: string[]; changes: { added: string[]; removed: string[]; changed: string[] };
};

// Canvases/Index
{ canvases: CanvasSummary[] }                       // ordem: date desc, updated_at desc

// Canvases/Show
{ canvas: CanvasSummary; version: Version; versions: Version[];   // versions: desc
  questions: Question[];                            // todas do canvas, abertas primeiro
  view_url: string;                                 // /c/{slug}/view?v=N&embed=1
  export_url: string;                               // /c/{slug}/export?v=N
  focus_question: number | null }                   // ?q=ID

// Questions/Index
{ questions: (Question & { canvas: { slug: string; title: string } })[] }
```

Polling com `usePoll(10000, { only: [...] })`: `['canvases']` no Index; `['canvas', 'versions', 'questions']` no Show; `['questions']` em Perguntas.

### 3.9 Ferramentas MCP (`POST /api/mcp`, etapa 2)

Transporte Streamable HTTP, só com resposta JSON (sem SSE):

- `initialize` responde com `protocolVersion` (ecoa a do cliente se for suportada), `capabilities: { tools: {} }` e `serverInfo: { name: "overthinking-canvas", version }`.
- Notificações respondem `202` sem corpo.
- `GET` e `DELETE` respondem `405`.
- Um `Origin` que não seja `http://127.0.0.1:8090` ou `http://localhost:8090` recebe `403`. É a proteção contra DNS rebinding.
- O CORS de `api/*` sai (`paths` vazio).

| Ferramenta | Entrada | Saída |
| --- | --- | --- |
| `canvas_catalog` | `{ blocks?: string[] }` | Catálogo compacto (como o `--catalog`). Com `blocks`, o `$defs["block.<nome>"]` completo de cada um, com `examples`. |
| `canvas_validate` | `{ path? , document?, base_dir? }` | `{ ok, errors[], warnings[] }`. Não grava nada. |
| `canvas_publish` | `{ path? , document?, base_dir?, note? }` | `{ slug, version, url, warnings[] }`, ou `isError` com `errors[]` |
| `canvas_list` | `{ query?, kind?, project? }` | Lista de `CanvasSummary` |
| `canvas_get` | `{ slug, version?, write_to? }` | O documento (ou o caminho escrito, com `write_to`), mais as versões |
| `canvas_questions` | `{ slug?, status?: 'open'\|'answered'\|'resolved'\|'all' }` | Perguntas com `anchor`, `frame_id`, `frame_title`, `label`, `item`, `version_number`, `replies` e `url` |
| `canvas_answer` | `{ question_id, body, version? }` | Grava a resposta (autor `agent`) e marca `answered` |
| `canvas_check` | `{ slug, version?, frames?: bool }` | `{ ok, problems[], warnings[], report, screenshots: {overview, thumb, mobile, frames:{id:path}} }` |
| `canvas_export` | `{ slug, version?, destination?: 'local'\|'waifuvault', write_to? }` | `local`: `{ path, bytes }`. `waifuvault`: `{ url, reused, bytes }` no bucket do `.env` |
| `canvas_upload_image` | `{ path }` | `{ url, width, height, sha256, reused }` (fase 2, seção 7) |

- `path` é um `canvas.json` no disco. Os arquivos de `sources.transcript.file` resolvem a partir da pasta dele, ou de `base_dir` quando o documento vem inline.
- Toda resposta de ferramenta é texto JSON em `content[0].text`.

### 3.10 Estados da pergunta

```text
               agente responde (canvas_answer)
  [open] ───────────────────────────────────────► [answered]
    ▲  ▲                                              │
    │  └──────────── eu respondo de novo ─────────────┤
    │                                                 │ eu resolvo
    │                                                 ▼
    └────────────── eu reabro ──────────────────── [resolved]
                                       (eu também posso resolver direto do open)
```

---

## 4. Etapas

### Etapa 1A · Backend (agente A)

**Contexto.** O scaffold (`laravel new --rust`) usa Postgres, Redis e SQS, escuta na 8000 e só tem a Welcome. O produto precisa rodar sem infra (SQLite), na 8090, guardar versões e perguntas e servir o HTML do motor. O `build.mjs` da skill fazia validação e leitura de transcript em Node: isso passa pro Rust, porque o servidor vira a porta de entrada.

```toml
# antes
[package]
name = "canvas"
laravel-rust = { version = "0.1", features = ["database-postgres", "redis", "sqs"] }
# depois
[package]
name = "overthinking-canvas"
laravel-rust = { version = "0.1", features = ["database-sqlite"] }
```

```ini
# .env depois
APP_NAME=overthinking-canvas
APP_URL=http://127.0.0.1:8090
SERVER_PORT=8090
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
QUEUE_CONNECTION=sync
```

```rust
// src/routes/web.rs, antes
route.get("/", welcome::show);
// depois: as rotas da tabela 3.7
```

Escopo:

1. Infra:
   - SQLite, porta 8090 e o pacote renomeado;
   - remover a Welcome do backend (handler e teste);
   - CORS sem `api/*`.
2. Migrations e models, conforme 3.2. Model, factory e enums no mesmo arquivo.
3. `src/support/canvas/` (ou nome melhor, seguindo a skill do framework):
   - validador do schema portado de `~/.claude/skills/canvas/scripts/lib/validate.mjs`, com o schema de `resources/canvas/schema.json` via `include_str!`;
   - as checagens cruzadas e os avisos do `build.mjs`;
   - o parser de transcript (meet/json, `aliases`, `redact`);
   - os `changes` entre versões e o `label` das perguntas.
4. Ações em `src/actions/canvases/`:
   - `validate`;
   - `publish`, transacional, que cria o canvas ou uma versão nova e atualiza os campos de resumo;
   - `ask`, `reply` (que reabre quando o autor é `me` e a pergunta está `answered`), `resolve` e `reopen`.
   - O agente E chama essas ações pelo MCP, então a API precisa ser pública e documentada no código.
5. Handlers e rotas de 3.7, props de 3.8 e o template `resources/views/canvas.html` de 3.4 (o `/export` embute os assets pelo manifest).
6. Testes HTTP pra todas as rotas, e testes diretos das ações e do validador.

**Comportamento esperado.**

```gherkin
Feature: Publicar e versionar canvases
    In order to never lose what the agent produced
    As Daniel
    I want every publish to become a new version

    Scenario: First publish creates the canvas
        Given no canvas with slug "2026-12-01-standup" exists
        When the publish action receives a valid document with meta.date "2026-12-01" and meta.slug "standup"
        Then a canvas "2026-12-01-standup" exists with current_version 1
        And version 1 lists every frame id in changes.added

    Scenario: Second publish of the same date and slug adds a version
        Given canvas "2026-12-01-standup" has version 1
        When the publish action receives a document where only frame "riscos" changed
        Then current_version is 2
        And version 2 has changes.changed equal to ["riscos"]

    Scenario: Invalid document is refused with readable errors
        When the publish action receives a block with type "banana"
        Then nothing is written
        And the errors contain "type \"banana\" desconhecido. Conhecidos:"

    Scenario: Broken references are refused
        When a document has a link to frame "nao-existe"
        Then the errors contain "links[0].to: quadro \"nao-existe\" não existe"

    Scenario: Transcript is parsed and redacted
        Given a Meet transcript file with a redact rule from "vitamin" to "that's good. Hi"
        When the document is published from its path
        Then the stored transcript has the note "[saudações e conversa pessoal omitidas]" in place of the lines between the markers
```

```gherkin
Feature: Perguntar no item
    In order to get context later
    As Daniel
    I want my question pinned to the item I clicked

    Scenario: Asking stores the anchor and a snapshot
        Given canvas "2026-12-01-standup" version 1 has an actions item at "/frames/5/body/0/items/2"
        When I post a question with that anchor, version 1 and body "por que ficou sem dono?"
        Then a question is stored with frame_id of frames[5], status "open" and the item JSON as snapshot
        And I am redirected back

    Scenario: Anchor that does not resolve is rejected
        When I post a question with anchor "/frames/99"
        Then I get a validation error on "anchor"

    Scenario: Question located in a newer version
        Given a question on "/frames/5/body/0/items/2" from version 1
        And version 2 keeps frame "acoes" at index 5 with that item
        When I open "/c/2026-12-01-standup?v=2"
        Then that question has located true and the view payload has a badge for that anchor

    Scenario: Replying to an answered question reopens it
        Given a question with status "answered"
        When I post a reply
        Then the status is "open" and the reply author is "me"
```

```gherkin
Feature: Servir o motor
    Scenario: View page carries the payload
        When I GET "/c/2026-12-01-standup/view?v=1&embed=1"
        Then the response is HTML with a "canvas-payload" script whose JSON has version 1 and embed true

    Scenario: Unknown version is a 404
        When I GET "/c/2026-12-01-standup?v=9"
        Then the response is 404

    Scenario: Path traversal never reads files
        When I GET "/c/..%2F..%2F.env/thumb.png"
        Then the response is 404

    Scenario: Export without a frontend build explains itself
        Given public/build/manifest.json does not exist
        When I GET "/c/2026-12-01-standup/export"
        Then the response is 503 and mentions "npm run build"
```

Pronto quando `cargo test`, `cargo clippy --all-targets` e `cargo fmt --check` passam, e o servidor sobe na 8090 sem Postgres nem Redis.

### Etapa 1B · Motor (agente B)

**Contexto.** O motor está em `~/.claude/skills/canvas/shell/` e já funciona como renderer de string (`blocks.js`) mais um runtime global (`runtime.js`) que depende de `document` e de ids fixos. O canvas feito à mão e aprovado (referências na seção 6) é a régua visual. Agora o motor roda dentro de um iframe e precisa de âncoras pra eu perguntar no item.

```js
// antes (shell/runtime.js)
const DATA = JSON.parse(document.getElementById("canvas-data").textContent);
const vp = $("#viewport"), world = $("#world");
// depois (resources/js/canvas/runtime.js)
export function mountCanvas(root, { data, transcript, embed, badges, onAsk, onOpen }) { ... return { focus, setBadges, destroy }; }
```

Escopo: os arquivos de 3.5, a ponte de 3.6, o relatório de checagem de 3.5 e mais estes dois itens:

1. `resources/canvas/examples/minimal.json`: um documento com **cada um dos 23 blocos** pelo menos uma vez, com transcript inline zero (`sources` ausente).
2. Uma entrada nova em `vite.config.ts`.

Verifique com uma página de teste no scratchpad. Ela carrega o build de `public/build` e injeta um payload com o `minimal.json`. Tire screenshot com o Chromium headless e compare com as referências.

**Comportamento esperado.**

```gherkin
Feature: Motor do canvas
    Scenario: Every block renders
        Given the payload document is resources/canvas/examples/minimal.json
        When standalone.ts boots
        Then <html> has data-booted "1"
        And there is no JavaScript error
        And each of the 23 block types appears at least once in the DOM

    Scenario: Anchors are JSON pointers
        Then every frame has data-anchor "/frames/<i>"
        And every block has data-anchor ".../body/<j>"
        And items of list-like blocks have data-anchor ending in "/<array>/<n>"

    Scenario: Asking from the embed
        Given embed is true
        When I hover an actions item and click "perguntar"
        Then the parent receives {source:"oc-canvas", type:"ask", anchor, label, frame_id}
        And dragging the canvas and ticking the checkbox still work

    Scenario: Badges
        When the parent posts {source:"oc-host", type:"badges", badges:{"/frames/1/body/0":2}}
        Then that block shows a bubble with 2
        And clicking the bubble posts {type:"open", anchor:"/frames/1/body/0"}

    Scenario: Check report
        Given the URL has "?check=1"
        When boot finishes
        Then <html data-report> holds the JSON from section 3.5

    Scenario: Export entry is self-contained
        When npm run build finishes
        Then public/build/manifest.json has the entry "resources/js/canvas/standalone.ts" with no "imports"
```

### Etapa 1C · Páginas (agente C)

**Contexto.** Hoje o front só tem `Welcome.tsx` e `Error.tsx`. O produto precisa de três telas, no **mesmo visual do canvas**: papel creme com pontos, Geist, Caveat nos acentos à mão, JetBrains Mono nos rótulos, só tema claro e UI em pt-BR. Copie os tokens de `~/.claude/skills/canvas/shell/canvas.css`. Nada de travessão "—" nem emoji na UI.

```text
  Canvases/Index (/)
  ┌──────────────────────────────────────────────────────────────────────┐
  │ overthinking-canvas          [ buscar…                 ]  Perguntas 3│
  │ tipo: [reunião] [estudo]   projeto: [acme]   tag: [...]  pessoa: ● │
  ├──────────────────────────────────────────────────────────────────────┤
  │ ┌────────────────┐ ┌────────────────┐ ┌────────────────┐             │
  │ │ [thumb 16:10]  │ │ [thumb]        │ │ [placeholder]  │             │
  │ │ Stand-up 01/12 │ │ Kickoff …      │ │ …              │             │
  │ │ reunião·acme │ │                │ │                │             │
  │ │ resumo 2 linhas│ │                │ │                │             │
  │ │ ●●● 15 quadros │ │                │ │                │             │
  │ │ 12 actions·v3  │ │                │ │                │             │
  │ │ 2 perguntas    │ │                │ │                │             │
  │ └────────────────┘ └────────────────┘ └────────────────┘             │
  └──────────────────────────────────────────────────────────────────────┘

  Canvases/Show (/c/{slug})
  ┌──────────────────────────────────────────────────────┬───────────────┐
  │ ← canvases   Stand-up 01/12   v2 de 3 [ver última]   │ Perguntas 2   │
  │ ┌──────────────────────────────────────────────────┐ │ Versões 3     │
  │ │                                                  │ ├───────────────┤
  │ │            iframe /c/{slug}/view?embed=1         │ │ SCO-112       │
  │ │                                                  │ │ "por que…"    │
  │ │                                                  │ │ agente: no …  │
  │ │                                                  │ │ [responder]   │
  │ │                                                  │ │ [resolver]    │
  │ └──────────────────────────────────────────────────┘ │ ─────────────  │
  │                                      [exportar HTML] │ nova pergunta │
  └──────────────────────────────────────────────────────┴───────────────┘
```

Escopo:

1. Páginas `Canvases/Index`, `Canvases/Show` e `Questions/Index`, com as props de 3.8, o polling e a ponte de 3.6 do lado da página:
   - `ask` abre "nova pergunta" com o `label`;
   - `open` abre a thread daquela âncora;
   - clicar numa pergunta manda `focus`, ou oferece "abrir a v{n}" se `located` for `false`;
   - `badges` é recalculado das props a cada atualização.
2. Formulários com `<Form>` do Inertia.
3. Remover a Welcome do front: página, pasta e imagens. Fontes no `app.html`.
4. Na etapa 1, rode `npm run types:check` e o lint só nos seus arquivos. **Não rode `npm run build`**: ele é do agente B nessa etapa.

**Comportamento esperado.**

```gherkin
Feature: Lista de canvases
    Scenario: Search narrows instantly
        Given the page has canvases "Stand-up 01/12" and "Kickoff openi"
        When I type "kick" in the search
        Then only "Kickoff openi" is shown

    Scenario: New canvas appears without reload
        Given the page is open
        When the agent publishes a new canvas
        Then within 10 seconds the new card appears

    Scenario: Empty state
        Given no canvas exists
        Then I see "Nenhum canvas ainda." with a hint to ask the agent
```

```gherkin
Feature: Perguntar pelo viewer
    Scenario: Ask from the canvas
        Given I am on "/c/2026-12-01-standup"
        When the iframe posts {type:"ask", anchor:"/frames/5/body/0/items/2", label:"SCO-112"}
        Then the panel shows "Nova pergunta" with "SCO-112"
        When I submit "por que ficou sem dono?"
        Then the question shows as "aberta" and the iframe receives the new badges

    Scenario: Question from another version
        Given a question with located false
        When I click it
        Then I see "Este item não existe nesta versão" and a link to "?v=<version_number>&q=<id>"

    Scenario: Old version banner
        When I open "?v=1" and the latest is 3
        Then a banner says "Você está vendo a v1 de 3" with a link to the latest
```

### Etapa 1D · Skill (agente D)

**Contexto.** A skill vira cliente do daemon. Ela não renderiza nem grava arquivo de canvas; ela **pensa o conteúdo** (o "conteúdo raso" era a maior dor), escreve o `canvas.json` num rascunho e fala com o MCP. Os blocos, o motor e o schema moram no servidor (`~/dev/canvas`, que depois muda de pasta).

Escopo:

1. `SKILL.md`, no formato da skill `writing-great-skills`:
   - descrição com gatilhos ("canvas infinito", "organiza isso num canvas", "monta um canvas de …", "responde minhas perguntas do canvas");
   - o fluxo de criar: material bruto → análise → `canvas_catalog` → rascunho em `/tmp/canvas/<slug>/canvas.json` → `canvas_validate` → `canvas_publish` → `canvas_check(frames: true)` → ler cada screenshot → corrigir e republicar até o check sair limpo → entregar a URL;
   - o fluxo de responder: `canvas_questions(status: "open")` → ir na fonte → `canvas_answer`, e republicar se o canvas mudar;
   - o que fazer se o MCP não responder: dizer pro usuário rodar `systemctl --user status overthinking-canvas`.
2. `references/method.md`: como fugir do conteúdo raso (veja o handoff no `CLAUDE.md` do servidor, passo A.7).
3. `references/meeting.md`: a receita de reunião.
4. `references/adding-blocks.md`: como criar um bloco, com o caminho de cada arquivo no servidor (3.5), o rebuild (`npm run build`, `cargo build --release`) e o `systemctl --user restart overthinking-canvas`.
5. `references/layout.md`: as armadilhas de layout do handoff (zoom, rótulo de link, rows).

**Comportamento esperado.**

```gherkin
Feature: Skill canvas
    Scenario: Triggering
        When I say "monta um canvas do stand-up de hoje"
        Then the skill loads and its first step asks for the rawest material available

    Scenario: Publishing loop
        Given the draft has a validation error
        Then the skill fixes the draft and calls canvas_validate again before canvas_publish

    Scenario: Answering
        When I say "responde minhas perguntas do canvas"
        Then the skill calls canvas_questions with status "open" and answers each with canvas_answer
```

### Etapa 2 · MCP, checagem e daemon (agente E)

**Contexto.** Com as ações (1A) e o motor (1B) prontos, falta a porta do agente (MCP), a checagem visual (o antigo `check.mjs`, agora dentro do daemon) e o serviço que sobe com o PC.

Escopo:

1. `POST /api/mcp`, conforme 3.9, chamando as ações de 1A.
2. `canvas_check`: Chromium headless em paralelo contra `APP_URL/c/{slug}/view?v=N&check=1`.
   - Lê `data-report` com `--dump-dom`.
   - Gera os screenshots `overview` (1600×1000), `thumb` (1200×750, `#thumb`), `mobile` (390×844, `#lista`) e um por quadro (`#<id>`), em `storage/app/checks/{slug}/v{n}/`.
   - Copia o thumb pra `storage/app/thumbs/{slug}.png` e grava em `canvases.thumb_path`.
   - Pega os erros de JS no stderr.
   - Problemas: zoom < 0,12; proporção fora de 0,9 a 2,6; `overlaps`, `overflow` e `cut_labels`; erro de JS.
   - Depois de cada `publish`, gera só o thumb, em segundo plano.
3. `scripts/install.sh`:
   - `npm run build` e `cargo build --release`;
   - a unit `~/.config/systemd/user/overthinking-canvas.service`, com `WorkingDirectory`, `APP_BASE_PATH`, `ExecStartPre=… migrate --force`, `Restart=on-failure` e `WantedBy=default.target`;
   - `systemctl --user enable --now`;
   - `curl /up`;
   - imprimir o `claude mcp add`.
   - Também um `scripts/uninstall.sh` e um `README.md` curto.

```gherkin
Feature: MCP
    Scenario: Handshake
        When a client posts initialize
        Then the response has serverInfo.name "overthinking-canvas" and capabilities.tools

    Scenario: Publish from a path
        Given /tmp/canvas/standup/canvas.json is valid
        When the client calls canvas_publish with that path
        Then the result has slug, version 1 and url "http://127.0.0.1:8090/c/<slug>"

    Scenario: Validation errors go back to the agent
        When the client calls canvas_publish with an invalid document
        Then the result has isError true and lists the errors

    Scenario: Foreign origin is blocked
        When a request arrives with Origin "https://evil.example"
        Then the response is 403

    Scenario: Answering
        Given an open question 7
        When the client calls canvas_answer with question_id 7
        Then question 7 is "answered" with a reply from "agent"
```

```gherkin
Feature: Daemon
    Scenario: Boot
        Given install.sh ran
        When I log in
        Then http://127.0.0.1:8090/up answers 200 without me running anything
```

### Etapa 3 · Integração (eu)

1. Juntar tudo: `npm run build`, `cargo test`, subir o daemon e passar o `minimal.json` pelo MCP.
2. Portar o stand-up de 01/12 pelo próprio fluxo da skill:
   - o documento fica no `storage/` e o transcript tem `redact`;
   - os screenshots do `canvas_check` precisam bater com os aprovados.
3. Testar o viewer de ponta a ponta com `agent-browser`: perguntar, responder pelo MCP e resolver.
4. Atualizar `CLAUDE.md` (sai o handoff, entra a arquitetura) e `AGENTS.md` (domínio), e limpar `shell/`, `scripts/` e `schema.json` da skill.

---

## 5. Regras pra todo mundo

- **Docs do framework:** a `docs/` não vem no crate 0.1.2. A cópia local está em `/home/danielhe4rt/anyhow/obsidian/artifacts/claude-1000/-home-danielhe4rt-anyhow-canvas/caab2610-185e-45d7-bfe5-577dd9e9c86f/scratchpad/lr-docs/*.md`. **Leia antes de usar uma API.** O código do crate está em `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.1.2/`.
- **Skills do projeto:** `.agents/skills/*/SKILL.md`.
- **Sem git.** Nada de `git init`, `git add` ou commit.
- **Comentários:** quase nenhum. Só pra um porquê que não é óbvio.
- **Texto:** UI em pt-BR, sem travessão "—" e sem emoji gráfico.
- **Processos:** não deixe servidor rodando em background quando terminar. Não mexa na porta 8090 se ela já estiver ocupada; use outra (`SERVER_PORT=8091 cargo run`) pra testar.
- **Navegador:** não abra o Chrome do usuário. Use o Chromium headless (`/usr/bin/chromium --headless=new --disable-gpu --hide-scrollbars --no-first-run --user-data-dir=<tmp> --virtual-time-budget=6000 --window-size=W,H --screenshot=<png> URL`) ou o `agent-browser`.

## 6. Referências

- Visual de referência: o canvas do kickoff openi4devs, um HTML feito à mão fora deste repositório.
- Régua de paridade: um stand-up real feito à mão e aprovado. Ele foi portado pro formato novo e vive só no banco local e em `storage/app/seed/` (ignorado pelo git), porque tem conteúdo de cliente.
- Motor original: a primeira versão da skill (`shell/` e `scripts/build.mjs`), hoje substituída por `resources/js/canvas/` e pelo validador em Rust.
- Produto: `PRODUCT.md`.

---

## 7. Fase 2: gráficos e mural de imagens (01/12/2026)

Pedido do Daniel: gráficos de verdade e um mural de screenshots. Decisões dele:

- **Gráficos:** ApexCharts, porque desenha em SVG e fica nítido no zoom do canvas.
- **Upload:** vem dos dois lados, do agente pelo MCP e dele pelo viewer (colar ou arrastar).
- **Hospedagem:** as imagens **sempre** vão pro WaifuVault, no bucket dele (`WAIFUVAULT_BUCKET_ID` no `.env`).
- **Destino:** cada imagem tem descrição e aponta pra um quadro ou item do canvas, ou pra uma URL.
- **Galeria:** o bloco é um mural no canvas e uma grade no modo leitura. O clique abre em tela cheia, com ← → por todas as imagens do canvas.

Os blocos `chart` e `imageboard` já estão em `resources/canvas/schema.json`. **Leia as duas entradas, com `x-use` e `examples`: elas são o contrato.**

### 7.1 Arquitetura

```text
  AGENTE                                    DANIEL (viewer)
    │ canvas_upload_image { path }            │ Ctrl+V · arrastar · botão "Adicionar imagem"
    ▼                                         ▼
  MCP ──► actions::images::upload ◄── POST /c/{slug}/images (multipart)
                 │  sha256 (dedup) · width/height · PUT multipart
                 ▼
        https://waifuvault.moe/rest/{bucket}  ──► { url, token }
                 │
                 ▼
        tabela images (sha256 unique, url, token, w, h, uploaded_by)
                 │
     agente: põe { src: url, width, height, caption, points_to } no canvas.json e publica
     viewer: actions::images::attach → versão nova (author me) com o item no mural
```

### 7.2 Backend (agente A2)

| Peça | Contrato |
| --- | --- |
| Config | Section `waifuvault`: `WAIFUVAULT_URL` (padrão `https://waifuvault.moe/rest`) e `WAIFUVAULT_BUCKET_ID` (opcional). Sem bucket, o PUT vai em `{url}`; com bucket, em `{url}/{bucket}`. |
| Tabela `images` | `id`, `sha256` unique, `url`, `token` nullable, `filename`, `mime`, `size`, `width`, `height`, `uploaded_by` (`me` ou `agent`), `created_at` e `updated_at`. |
| `images::upload(bytes, filename, Author) -> Image` | Aceita png, jpeg, gif e webp, até 20 MB, conferindo os bytes e não a extensão. Lê `width` e `height`. Se o `sha256` já existe, devolve a imagem gravada sem subir de novo. O PUT multipart usa o campo `file` e lê `url` e `token` do JSON. Erro HTTP do WaifuVault vira erro legível: `o WaifuVault respondeu 5xx: …`. |
| `images::attach(canvas, base_version, item, target) -> Published` | Cria uma versão nova a partir da **última** versão, com `author: me` e a nota `imagem: <caption sem markdown, até 60>`. Destino: (1) o bloco `imageboard` em `target`, se a âncora resolve e o `frame_id` bate (regra da 3.3); (2) senão, o primeiro `imageboard` do documento; (3) senão, um quadro novo `imagens` (ou `imagens-2`…) com título "Imagens" e um `imageboard`, que entra numa linha nova de `layout.rows` quando `rows` existe. |
| `POST /c/{canvas}/images` | Handler `canvas_images::store`, multipart: `file` (obrigatório), `caption` (obrigatório, até 500), `version` (int), `target` (âncora, opcional), `points_to_url` (http/https, opcional), `points_to_anchor` (opcional, resolve na versão), `points_to_label` (opcional). Redirect pra `/c/{slug}` (última versão) com flash `imagem adicionada`. Leia `requests.md` (uploads) e `validation.md` (regras de arquivo). |
| MCP `canvas_upload_image` | `{ path }` → `{ url, width, height, sha256, reused }`, com `uploaded_by: agent`. Não mexe em canvas nenhum. Entra no `tools/list`. |
| Validação | `points_to` precisa de exatamente um entre `frame`, `anchor` e `url` (erro). `points_to.frame` inexistente dá erro no mesmo formato dos links. `points_to.anchor` que não resolve dá erro. Item de `imageboard` sem `width`/`height` dá o aviso `imagem sem width/height: o layout pode pular`. |
| Testes | Fake do client HTTP (`client::fake()`, veja `http-client.md`), **nunca** o WaifuVault real. Cobrem: upload com dedup, tipo inválido, os três destinos do `attach`, o handler multipart, a ferramenta MCP e as checagens de `points_to`. |

### 7.3 Motor (agente B2)

- **Dependência:** `npm install apexcharts`. A entrada `standalone.ts` continua **num chunk só, sem `imports`** (nada de import dinâmico).
- **`chart`:**
  - converte o bloco em opções do ApexCharts: paleta dos tokens (nomes de cor → hex), fontes Geist e JetBrains Mono, sem toolbar, **sem animação**, `y_format` com `{v}`, anotações, `x_type`, `stacked`, `horizontal`, tipo por série;
  - pie, donut e radialBar usam `categories` como rótulos e a primeira série como valores; `apex` entra por cima com deep merge;
  - todos os gráficos terminam o `render()` **antes** do layout e do `data-booted`, e são destruídos no `destroy()`;
  - tooltip correto com o mundo em `transform: scale`. Se não der, desligue o tooltip no modo canvas e mantenha no modo leitura;
  - o bloco ganha `data-anchor`.
- **`imageboard`:**
  - `mural`: polaroids com rotação pequena e determinística pelo índice. `grid`: grade reta;
  - o `img` sai com `width` e `height` (aspect-ratio) e `loading="eager"`;
  - a legenda aceita mini-markdown, e o chip "→ rótulo" usa o título do quadro, o rótulo do item ou o domínio da URL;
  - item com `data-anchor` em `/items/n`;
  - o motor espera as imagens carregarem (timeout 4 s) antes do layout e do `data-booted`. Imagem que falhou vira placeholder e aviso no `report.warnings`.
- **Lightbox** (camada de UI do motor):
  - abre com clique na imagem, em tela cheia, `object-fit: contain`, legenda, chip `points_to` e contador "3 / 12";
  - ← → (teclas e botões) percorrem **todas** as imagens do canvas na ordem dos quadros;
  - Esc ou clique no fundo fecha;
  - o chip com `frame`/`anchor` fecha o lightbox e chama `focus`; com `url`, abre em aba nova;
  - funciona em canvas, leitura, mobile e embed. No modo leitura, o `imageboard` vira grade (`repeat(auto-fill, minmax(220px, 1fr))`).
- **Ponte** (acréscimos à 3.6, só no `embed`):

| De → para | `type` | Campos |
| --- | --- | --- |
| motor → página | `image` | `file` (File/Blob, clone estruturado), `target` (âncora do `imageboard` sob o ponteiro, ou `null`) |
| motor → página | `picked` | `anchor`, `label`, `frame_id` |
| motor → página | `pick-cancel` | |
| página → motor | `pick` | (entra no modo "apontar") |

  - `image` dispara com **Ctrl+V** quando a área de transferência tem imagem (o alvo é o `imageboard` sob o último ponteiro) e com **soltar** arquivos de imagem no canvas (o alvo é o `imageboard` sob o ponto). Ao arrastar, aparece um overlay "Solte pra adicionar ao mural".
  - Modo `pick`: igual ao "perguntar", mas a pílula diz "apontar aqui" e o contorno é verde. O clique manda `picked`; Esc manda `pick-cancel`.
- **`minimal.json`:**
  - ganha um quadro com dois `chart` (`line` com anotação e `donut`);
  - ganha um quadro com `imageboard` de 3 imagens **sintéticas** (gere PNGs no Chromium headless com conteúdo inventado e suba com `source ~/.waifu_rc && ~/anyhow/dotfiles/bin/waifu-it <png>`), com `width`/`height`, `points_to` de frame, de anchor e de url;
  - o check continua limpo.

### 7.4 Páginas e skill (agente C2)

- **`Canvases/Show`:**
  - mensagem `image` abre "Nova imagem" no painel, com:
    - prévia (`URL.createObjectURL`);
    - legenda obrigatória;
    - "Aponta pra" (nada, URL, ou "Escolher item no canvas", que manda `pick` e mostra a âncora escolhida quando chega `picked`);
    - envio multipart pro `POST /c/{slug}/images` com `version` e `target`;
    - estado "Subindo pro WaifuVault…";
  - botão "Adicionar imagem" no topo, com `<input type="file" accept="image/*">` e `target: null`, pra quem não quer colar;
  - erro de validação aparece no formulário.
- **Tipos** da ponte atualizados em `resources/js/types/bridge.ts`.
- **Skill** (`~/.claude/skills/canvas/`):
  - `SKILL.md` e `references/` passam a cobrir `chart` (quando usar em vez de `bars`/`stats`) e `imageboard`;
  - o fluxo de imagens: `canvas_upload_image { path }` → item com `src`, `width`, `height`, `caption` e `points_to` → `canvas_publish`;
  - o aviso: **URL do WaifuVault é pública pra quem tiver o link**.

### 7.5 Comportamento esperado

```gherkin
Feature: Gráficos
    Scenario: Line chart with a goal
        Given a chart block of type "line" with categories, two series, y_format "{v} ms" and an annotation y 800 "meta"
        When the canvas boots
        Then an SVG chart is drawn before data-booted
        And the y axis labels end in " ms" and a dashed line labeled "meta" crosses y 800

    Scenario: Sharp at zoom
        When I zoom the canvas to 300%
        Then the chart stays an SVG with no blur
```

```gherkin
Feature: Mural de imagens
    Scenario: Agent uploads and publishes
        Given a PNG at /tmp/canvas/x/login.png
        When the agent calls canvas_upload_image with that path
        Then the daemon PUTs it to WaifuVault once and returns url, width and height
        And calling it again with the same file returns reused true without a new PUT

    Scenario: Daniel pastes a screenshot
        Given I am on "/c/2026-12-01-standup" and the canvas has an imageboard in frame "evidencias"
        When I hover the mural and press Ctrl+V with an image in the clipboard
        Then the panel shows "Nova imagem" with the preview
        When I write "Login quebrado" and choose "Escolher item no canvas" and click frame "riscos"
        And I submit
        Then a new version exists with author "me" and the item at the end of that mural
        And its points_to.anchor is the pointer of frame "riscos"

    Scenario: No mural yet
        Given the canvas has no imageboard
        When I add an image
        Then the new version has a frame "imagens" with one imageboard holding the image

    Scenario: Fullscreen gallery
        Given two imageboards with 2 and 3 images
        When I click the second image of the first mural
        Then the lightbox shows "2 / 5" with its caption and chip
        When I press → three times
        Then it shows "5 / 5"
        When I click the chip pointing to frame "riscos"
        Then the lightbox closes and the camera flies to "riscos"

    Scenario: Reading mode
        When I switch to "Modo leitura"
        Then each imageboard is a grid and clicking an image opens the same lightbox

    Scenario: Broken pointer is refused
        When a document has an image with points_to.frame "nao-existe"
        Then publishing fails with "points_to.frame: quadro \"nao-existe\" não existe"
```
