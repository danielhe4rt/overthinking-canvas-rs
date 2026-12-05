# overthinking-canvas: implementation plan

> Status on 2026-12-01: stages 1, 2 and 3 are done. This is the source of truth for whoever implements. The product is in `PRODUCT.md`. This file defines **contracts**: routes, props, payloads, messages and who owns which file. If a contract must change, say so in the final report. Do not change it on your own.

---

## 1. Architecture

```text
  ┌──────────────────────┐  MCP (JSON-RPC over HTTP)    ┌─────────────────────────────────────────────┐
  │ Claude Code          │ ───────────────────────────► │ overthinking-canvas  (Rust binary, :8090)   │
  │ canvas skill         │   POST /api/mcp              │                                             │
  │ (~/.claude/skills/)  │ ◄─────────────────────────── │  src/http/handlers/mcp.rs                   │
  └──────────────────────┘   ok · errors · paths        │        │                                    │
                                                        │        ▼                                    │
                                                        │  src/actions/canvases/  publish · ask ·     │
                                                        │                         reply · check       │
                                                        │        │                                    │
                                                        │        ▼                                    │
                                                        │  SQLite (storage/app/database.sqlite):      │
                                                        │  canvases · canvas_versions · questions ·   │
                                                        │  replies                                    │
                                                        │                                             │
                                                        │  Inertia (React):  /  ·  /c/{slug}  ·       │
                                                        │                    /questions               │
                                                        │  Engine HTML:      /c/{slug}/view           │
                                                        │                    /c/{slug}/export         │
                                                        └──────────────┬──────────────────────────────┘
                                                                       │ systemd --user (starts at login)
                                                                       ▼
                                                              http://127.0.0.1:8090
```

```text
  The canvas engine runs in the browser, inside an iframe:

  ┌──────────── /c/{slug}  (Inertia page: Canvases/Show) ─────────────────────────┐
  │ ┌──────────────────────────────────────────────────┐ ┌──────────────────────┐ │
  │ │ <iframe src="/c/{slug}/view?v=N&embed=1">        │ │ side panel           │ │
  │ │                                                  │ │  Questions · Versions│ │
  │ │  resources/js/canvas/standalone.ts               │ │                      │ │
  │ │  reads #canvas-payload →                         │ │                      │ │
  │ │  renderCanvas → mountCanvas                      │ │                      │ │
  │ │                                                  │ │                      │ │
  │ │        postMessage  ◄────────────────────────────┼─┤ badges · focus       │ │
  │ │        postMessage  ─────────────────────────────┼─► ready · ask · open   │ │
  │ └──────────────────────────────────────────────────┘ └──────────────────────┘ │
  └───────────────────────────────────────────────────────────────────────────────┘
```

The iframe isolates the canvas CSS from Tailwind (the preflight would break the visual). `/view` and `/export` use the **same engine**: what I see is what I export.

---

## 2. Who owns what

Agents work in parallel in the same folder, without git. **Only edit the files in your row.** Do you need something outside it? Write it in the final report.

| Owner | Files |
| --- | --- |
| **A · backend** | `Cargo.toml`, `.env`, `.env.example`, `src/**` (except `src/http/handlers/mcp.rs` and `src/actions/canvases/check.rs`), `database/**`, `tests/**` (except `tests/mcp.rs` and `tests/check.rs`), `resources/views/canvas.html` |
| **B · engine** | `resources/js/canvas/**`, `resources/canvas/examples/**`, `vite.config.ts`. **The only one that runs `npm run build` in stage 1.** |
| **C · pages** | `resources/js/pages/**`, `resources/js/components/**`, `resources/js/layouts/**`, `resources/js/types/**`, `resources/js/app.tsx`, `resources/css/app.css`, `resources/views/app.html`, `resources/js/welcome/**`, `resources/images/**` |
| **D · skill** | `~/.claude/skills/canvas/SKILL.md`, `~/.claude/skills/canvas/references/**`. **Do not delete** the skill's `shell/`, `scripts/` or `schema.json`. |
| **E · MCP and daemon** (stage 2) | `src/http/handlers/mcp.rs`, `src/actions/canvases/check.rs`, `tests/mcp.rs`, `tests/check.rs`, `scripts/**`, `README.md`; plus the registration lines in `src/routes/api.rs` and in the `mod.rs` files |
| **me · integration** (stage 3) | everything else, `PLAN.md`, `CLAUDE.md`, `AGENTS.md` |

`resources/canvas/schema.json` is **read-only** for everyone. It was already copied from the skill. Only stage 3 changes it.

---

## 3. Contracts

### 3.1 Canvas identity

- The canvas `slug` = `"{meta.date}-{meta.slug}"`, for example `2026-12-01-daily-standup`. It is the route key (`#[model(route_key = "slug")]`) and the name that the MCP uses.
- Publishing a document with the same `meta.date` and `meta.slug` creates a **new version** of the same canvas. There is no "overwrite".
- Versions are numbered from 1 (`canvas_versions.number`), and `canvases.current_version` points to the latest one.

### 3.2 Database (SQLite, `storage/app/database.sqlite`)

```text
  canvases                         canvas_versions                   questions                       replies
  ────────                         ───────────────                   ─────────                       ───────
  id                               id                                id                              id
  slug  (unique)                   canvas_id → canvases (cascade)    canvas_id → canvases (cascade)  question_id → questions (cascade)
  title                            number   unique(canvas_id,number) version_number                  author   'me' | 'agent'
  summary                          document      json                anchor        JSON pointer      body     text
  date        'YYYY-MM-DD'         transcript    json  nullable      frame_id      frame id          version_number  nullable
  kind        nullable             warnings      json  [string]      label         short text        created_at · updated_at
  project     nullable             changes       json  {added,       item          json (snapshot)
  tags        json [string]                      removed,changed}    body          text
  people      json [{id,name,      note          nullable            status  'open'|'answered'|'resolved'
               color}]             author   'me' | 'agent'           created_at · updated_at
  frame_count                      created_at · updated_at
  action_count
  has_transcript  bool
  current_version
  thumb_path  nullable
  thumb_dark_path  nullable
  created_at · updated_at
```

- `changes` compares the frames by `id` with the previous version: `added`, `removed`, `changed` (different JSON). In v1, all frames go into `added`.
- The question `label`: what the client sent or, if it is empty, the first non-empty text of the item among `title`, `text`, `label`, `name`, `quote`, `what`. No markdown and at most 120 characters. If nothing fits, it uses the frame title.
- `item` keeps the snapshot of the JSON that `anchor` points to, in the version where I asked. This way the agent has the context even if the item disappears later.

### 3.3 Anchors (the "clicked item")

The anchor is a **JSON Pointer** (RFC 6901) into the version document:

| Click on | Anchor |
| --- | --- |
| frame | `/frames/3` |
| block | `/frames/3/body/1` |
| block inside `columns` | `/frames/3/body/0/columns/1/2` |
| item of a block | `/frames/3/body/1/items/2` (or `events/4`, `owners/0`, `steps/1`, `groups/2`, `rows/5`…) |

Rules:

- The backend **rejects** an anchor that does not resolve with `serde_json::Value::pointer` in the document of that version (422).
- The `frame_id` comes from `document.frames[i].id`.
- **Locate in another version M:** the question "shows" in M when `M.pointer(anchor)` exists **and** `M.frames[i].id == frame_id`. If not, it stays outside this version: it stays in the list and shows in the version where it was asked.

### 3.4 Engine payload (backend → engine)

`GET /c/{slug}/view` and `GET /c/{slug}/export` return an HTML with:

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
  "transcript": [ { "t": "00:06:50", "lines": [ ["daniel", "line"], ["", "[passage omitted]"] ] } ],
  "badges": { "/frames/2/body/1/items/0": 2 }
}
```

- `transcript` is `null` when there is none. The format is the one from the old `build.mjs` (`loadTranscript`), with `aliases` and `redact` already applied.
- `badges` counts the questions of each anchor that shows in this version. In `/export` it is always `{}`.
- The JSON must survive `</script>` inside strings: escape `<` as `\u003c`.

The full HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  {% include "theme" %}
  <title>{meta.title}</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700;800&family=Caveat:wght@600;700&family=JetBrains+Mono:wght@400;600&display=swap">
  <!-- /view:   {{ vite("resources/js/canvas/standalone.ts") }}  (dev and prod) -->
  <!-- /export: <style>{css from the manifest}</style>                         -->
</head>
<body>
  <script type="application/json" id="canvas-payload">…</script>
  <!-- /export: <script type="module">{js from the manifest}</script> -->
</body>
</html>
```

`/export` reads `public/build/manifest.json`, finds the `resources/js/canvas/standalone.ts` entry and embeds the `file` and each `css[]`. If the manifest or the entry does not exist, it returns 503 with "Run `npm run build`.". **The engine makes sure that this entry comes out in a single chunk, without `imports`.**

### 3.5 Engine (`resources/js/canvas/`)

| File | Role |
| --- | --- |
| `blocks.js` | String renderers, from the skill (`shell/blocks.js`), with `data-anchor` on frames, blocks and items. |
| `render.js` | `renderCanvas(document, { transcript }) → { html, data, warnings }`. It is what `build.mjs` did, without a file and without validation. |
| `ui.js` | The `shell/ui.html` as a template. |
| `runtime.js` | `mountCanvas(root, { data, transcript, embed, badges, onAsk, onOpen }) → { focus(anchor), setBadges(map), destroy() }`. It is `shell/runtime.js` without global state. |
| `canvas.css` | The `shell/canvas.css` plus the CSS for the anchor, the badge and the "ask" button. |
| `bridge.js` | The `postMessage` bridge (3.6). |
| `standalone.ts` | The Vite entry: reads `#canvas-payload`, renders, mounts and connects the bridge when `embed` is `true`. |

Hooks that the `runtime` keeps:

- `#<frameId>` opens focused, `#lista` opens in reading mode and `#thumb` hides the UI (`#thumb&dark` in the dark theme).
- `localStorage` per `slug`.
- `data-booted="1"` on `<html>` when it finishes.
- `window.__canvas = { …, report() }`.

**Check report:** with `?check=1` in the URL, after boot the engine writes `JSON.stringify(report())` to `document.documentElement.dataset.report`.

```json
{
  "booted": true,
  "viewport": { "w": 1600, "h": 1000 },
  "frames": 15,
  "overview_zoom": 0.21,
  "aspect": 1.58,
  "overlaps": [["hero", "thursday"]],
  "overflow": [{ "frame": "risks", "anchor": "/frames/11/body/0", "scroll": 920, "client": 880 }],
  "cut_labels": [{ "label": "blocks", "from": "queue", "to": "actions", "frame": "message" }],
  "warnings": ["owner \"ana\" does not exist in people"]
}
```

### 3.6 Bridge between iframe and page

Every message is `{ source, type, ... }`, and the receiver checks `event.origin === location.origin`.

| From → to | `source` | `type` | Fields |
| --- | --- | --- | --- |
| engine → page | `oc-canvas` | `ready` | `slug`, `version` |
| engine → page | `oc-canvas` | `ask` | `anchor`, `label`, `frame_id` |
| engine → page | `oc-canvas` | `open` | `anchor` (clicked the badge) |
| page → engine | `oc-host` | `badges` | `badges: {anchor: n}` |
| page → engine | `oc-host` | `focus` | `anchor` (flies to the frame and flashes the item) |

In `embed`, hovering an element with `data-anchor` (the innermost one under the cursor) shows an outline and an **"ask"** pill. `Alt+click` does the same. None of this can get in the way of dragging, checkboxes or links.

### 3.7 Web routes (Inertia, `web` group)

| Method and path | Handler | Response |
| --- | --- | --- |
| `GET /` | `canvases::index` | `Canvases/Index` |
| `GET /c/{canvas}` `?v=N&q=ID` | `canvases::show` | `Canvases/Show` (404 if the version does not exist) |
| `GET /c/{canvas}/view` `?v=N&embed=1` | `canvas_views::show` | Engine HTML (3.4) |
| `GET /c/{canvas}/export` `?v=N` | `canvas_exports::show` | Self-contained HTML |
| `GET /c/{canvas}/thumb.png` | `canvas_thumbnails::show` | PNG or 404. `?theme=dark` is the dark one |
| `GET /questions` | `questions::index` | `Questions/Index` |
| `POST /c/{canvas}/questions` | `questions::store` | redirect back |
| `POST /questions/{question}/replies` | `question_replies::store` | redirect back (author `me`) |
| `POST /questions/{question}/resolution` | `question_resolutions::store` | redirect back (`resolved`) |
| `DELETE /questions/{question}/resolution` | `question_resolutions::destroy` | redirect back (`open`) |
| `POST /api/mcp` | `mcp::store` (stage 2) | JSON-RPC |

Validation of `POST /c/{canvas}/questions`: `version` (int, exists), `anchor` (resolves, 3.3), `body` (required, up to 4000), `label` (optional, up to 200). `#[validate(anyone)]`: it is local, with no login.

### 3.8 Inertia props

```ts
type CanvasSummary = {
  slug: string; title: string; summary: string; date: string;
  kind: string | null; project: string | null; tags: string[];
  people: { id: string; name: string; color: string }[];
  frame_count: number; action_count: number; has_transcript: boolean;
  current_version: number; open_questions: number;
  thumb_url: string | null; thumb_dark_url: string | null; updated_at: string;
};

type Reply = { id: number; author: 'me' | 'agent'; body: string; version_number: number | null; created_at: string };

type Question = {
  id: number; version_number: number; anchor: string; frame_id: string; label: string;
  body: string; status: 'open' | 'answered' | 'resolved'; created_at: string;
  located: boolean;          // shows in the open version (3.3)
  replies: Reply[];
};

type Version = {
  number: number; note: string | null; author: 'me' | 'agent'; created_at: string;
  warnings: string[]; changes: { added: string[]; removed: string[]; changed: string[] };
};

// Canvases/Index
{ canvases: CanvasSummary[] }                       // order: date desc, updated_at desc

// Canvases/Show
{ canvas: CanvasSummary; version: Version; versions: Version[];   // versions: desc
  questions: Question[];                            // all of the canvas, open first
  view_url: string;                                 // /c/{slug}/view?v=N&embed=1
  export_url: string;                               // /c/{slug}/export?v=N
  focus_question: number | null }                   // ?q=ID

// Questions/Index
{ questions: (Question & { canvas: { slug: string; title: string } })[] }
```

Polling with `usePoll(10000, { only: [...] })`: `['canvases']` on Index; `['canvas', 'versions', 'questions']` on Show; `['questions']` on Questions.

### 3.9 MCP tools (`POST /api/mcp`, stage 2)

Streamable HTTP transport, with JSON responses only (no SSE):

- `initialize` responds with `protocolVersion` (echoes the client's one if it is supported), `capabilities: { tools: {} }` and `serverInfo: { name: "overthinking-canvas", version }`.
- Notifications respond `202` with no body.
- `GET` and `DELETE` respond `405`.
- An `Origin` that is not `http://127.0.0.1:8090` or `http://localhost:8090` gets `403`. This is the protection against DNS rebinding.
- The CORS for `api/*` goes away (empty `paths`).

| Tool | Input | Output |
| --- | --- | --- |
| `canvas_catalog` | `{ blocks?: string[] }` | Compact catalog (like `--catalog`). With `blocks`, the full `$defs["block.<name>"]` of each one, with `examples`. |
| `canvas_validate` | `{ path? , document?, base_dir? }` | `{ ok, errors[], warnings[] }`. Writes nothing. |
| `canvas_publish` | `{ path? , document?, base_dir?, note? }` | `{ slug, version, url, warnings[] }`, or `isError` with `errors[]` |
| `canvas_lab_append` | `{ slug, lab, add, note, base_version? }` | Adds to an `agentlab` block and publishes the next version. Same output as `canvas_publish` |
| `canvas_list` | `{ query?, kind?, project? }` | List of `CanvasSummary` |
| `canvas_get` | `{ slug, version?, write_to? }` | The document (or the written path, with `write_to`), plus the versions |
| `canvas_questions` | `{ slug?, status?: 'open'\|'answered'\|'resolved'\|'all' }` | Questions with `anchor`, `frame_id`, `frame_title`, `label`, `item`, `version_number`, `replies` and `url` |
| `canvas_answer` | `{ question_id, body, version? }` | Stores the answer (author `agent`) and marks it `answered` |
| `canvas_check` | `{ slug, version?, frames?: bool }` | `{ ok, problems[], warnings[], report, screenshots: {overview, thumb, mobile, frames:{id:path}} }` |
| `canvas_export` | `{ slug, version?, destination?: 'local'\|'waifuvault', write_to? }` | `local`: `{ path, bytes }`. `waifuvault`: `{ url, reused, bytes }` in the bucket from `.env` |
| `canvas_upload_image` | `{ path }` | `{ url, width, height, sha256, reused }` (phase 2, section 7) |

- `path` is a `canvas.json` on disk. The `sources.transcript.file` files resolve from its folder, or from `base_dir` when the document comes inline.
- Every tool response is JSON text in `content[0].text`.

### 3.10 Question states

```text
               agent answers (canvas_answer)
  [open] ───────────────────────────────────────► [answered]
    ▲  ▲                                              │
    │  └──────────── I reply again ───────────────────┤
    │                                                 │ I resolve
    │                                                 ▼
    └────────────── I reopen ──────────────────── [resolved]
                                       (I can also resolve straight from open)
```

---

## 4. Stages

### Stage 1A · Backend (agent A)

**Context.** The scaffold (`laravel new --rust`) uses Postgres, Redis and SQS, listens on 8000 and has only the Welcome page. The product must run with no infra (SQLite), on 8090, store versions and questions and serve the engine HTML. The skill's `build.mjs` did validation and transcript parsing in Node: this moves to Rust, because the server becomes the entry point.

```toml
# before
[package]
name = "canvas"
laravel-rust = { version = "0.1", features = ["database-postgres", "redis", "sqs"] }
# after
[package]
name = "overthinking-canvas"
laravel-rust = { version = "0.1", features = ["database-sqlite"] }
```

```ini
# .env after
APP_NAME=overthinking-canvas
APP_URL=http://127.0.0.1:8090
SERVER_PORT=8090
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
QUEUE_CONNECTION=sync
```

```rust
// src/routes/web.rs, before
route.get("/", welcome::show);
// after: the routes from table 3.7
```

Scope:

1. Infra:
   - SQLite, port 8090 and the renamed package;
   - remove the Welcome page from the backend (handler and test);
   - CORS without `api/*`.
2. Migrations and models, as in 3.2. Model, factory and enums in the same file.
3. `src/support/canvas/` (or a better name, following the framework skill):
   - the schema validator ported from `~/.claude/skills/canvas/scripts/lib/validate.mjs`, with the schema from `resources/canvas/schema.json` through `include_str!`;
   - the cross checks and the warnings from `build.mjs`;
   - the transcript parser (meet/json, `aliases`, `redact`);
   - the `changes` between versions and the question `label`.
4. Actions in `src/actions/canvases/`:
   - `validate`;
   - `publish`, transactional, which creates the canvas or a new version and updates the summary fields;
   - `ask`, `reply` (which reopens the question when the author is `me` and the question is `answered`), `resolve` and `reopen`.
   - Agent E calls these actions through the MCP, so the API must be public and documented in the code.
5. Handlers and routes from 3.7, props from 3.8 and the `resources/views/canvas.html` template from 3.4 (`/export` embeds the assets through the manifest).
6. HTTP tests for all routes, and direct tests for the actions and the validator.

**Expected behavior.**

```gherkin
Feature: Publish and version canvases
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
        When the publish action receives a document where only frame "risks" changed
        Then current_version is 2
        And version 2 has changes.changed equal to ["risks"]

    Scenario: Invalid document is refused with readable errors
        When the publish action receives a block with type "banana"
        Then nothing is written
        And the errors contain "type \"banana\" unknown. Known:"

    Scenario: Broken references are refused
        When a document has a link to frame "does-not-exist"
        Then the errors contain "links[0].to: frame \"does-not-exist\" does not exist"

    Scenario: Transcript is parsed and redacted
        Given a Meet transcript file with a redact rule from "vitamin" to "that's good. Hi"
        When the document is published from its path
        Then the stored transcript has the note "[greetings and personal talk omitted]" in place of the lines between the markers
```

```gherkin
Feature: Ask on the item
    In order to get context later
    As Daniel
    I want my question pinned to the item I clicked

    Scenario: Asking stores the anchor and a snapshot
        Given canvas "2026-12-01-standup" version 1 has an actions item at "/frames/5/body/0/items/2"
        When I post a question with that anchor, version 1 and body "why does it have no owner?"
        Then a question is stored with frame_id of frames[5], status "open" and the item JSON as snapshot
        And I am redirected back

    Scenario: Anchor that does not resolve is rejected
        When I post a question with anchor "/frames/99"
        Then I get a validation error on "anchor"

    Scenario: Question located in a newer version
        Given a question on "/frames/5/body/0/items/2" from version 1
        And version 2 keeps frame "actions" at index 5 with that item
        When I open "/c/2026-12-01-standup?v=2"
        Then that question has located true and the view payload has a badge for that anchor

    Scenario: Replying to an answered question reopens it
        Given a question with status "answered"
        When I post a reply
        Then the status is "open" and the reply author is "me"
```

```gherkin
Feature: Serve the engine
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

Done when `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass, and the server starts on 8090 without Postgres or Redis.

### Stage 1B · Engine (agent B)

**Context.** The engine is in `~/.claude/skills/canvas/shell/` and already works as a string renderer (`blocks.js`) plus a global runtime (`runtime.js`) that depends on `document` and on fixed ids. The hand-made and approved canvas (references in section 6) is the visual benchmark. Now the engine runs inside an iframe and needs anchors so that I can ask on the item.

```js
// before (shell/runtime.js)
const DATA = JSON.parse(document.getElementById("canvas-data").textContent);
const vp = $("#viewport"), world = $("#world");
// after (resources/js/canvas/runtime.js)
export function mountCanvas(root, { data, transcript, embed, badges, onAsk, onOpen }) { ... return { focus, setBadges, destroy }; }
```

Scope: the files from 3.5, the bridge from 3.6, the check report from 3.5 and these two items:

1. `resources/canvas/examples/minimal.json`: a document with **each of the 23 blocks** at least once, with zero inline transcript (no `sources`).
2. A new entry in `vite.config.ts`.

Verify with a test page in the scratchpad. It loads the build from `public/build` and injects a payload with `minimal.json`. Take a screenshot with headless Chromium and compare it with the references.

**Expected behavior.**

```gherkin
Feature: Canvas engine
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
        When I hover an actions item and click "ask"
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

### Stage 1C · Pages (agent C)

**Context.** Today the front end has only `Welcome.tsx` and `Error.tsx`. The product needs three screens, with the **same look as the canvas**: cream paper with dots, Geist, Caveat for the hand-drawn accents, JetBrains Mono for the labels, light and dark themes (`resources/views/theme.html`) and UI in English. Copy the tokens from `~/.claude/skills/canvas/shell/canvas.css`. No em dash (U+2014) and no emoji in the UI.

```text
  Canvases/Index (/)
  ┌──────────────────────────────────────────────────────────────────────┐
  │ overthinking-canvas          [ search…                 ]  Questions 3│
  │ type: [meeting] [study]   project: [acme]   tag: [...]  person: ●    │
  ├──────────────────────────────────────────────────────────────────────┤
  │ ┌────────────────┐ ┌────────────────┐ ┌────────────────┐             │
  │ │ [thumb 16:10]  │ │ [thumb]        │ │ [placeholder]  │             │
  │ │ Stand-up Dec 1 │ │ Kickoff …      │ │ …              │             │
  │ │ meeting·acme   │ │                │ │                │             │
  │ │ 2-line summary │ │                │ │                │             │
  │ │ ●●● 15 frames  │ │                │ │                │             │
  │ │ 12 actions·v3  │ │                │ │                │             │
  │ │ 2 questions    │ │                │ │                │             │
  │ └────────────────┘ └────────────────┘ └────────────────┘             │
  └──────────────────────────────────────────────────────────────────────┘

  Canvases/Show (/c/{slug})
  ┌──────────────────────────────────────────────────────┬───────────────┐
  │ ← canvases   Stand-up Dec 1   v2 of 3 [see latest]   │ Questions 2   │
  │ ┌──────────────────────────────────────────────────┐ │ Versions 3    │
  │ │                                                  │ ├───────────────┤
  │ │            iframe /c/{slug}/view?embed=1         │ │ SCO-112       │
  │ │                                                  │ │ "why…"        │
  │ │                                                  │ │ agent: no …   │
  │ │                                                  │ │ [reply]       │
  │ │                                                  │ │ [resolve]     │
  │ └──────────────────────────────────────────────────┘ │ ───────────── │
  │                                        [export HTML] │ new question  │
  └──────────────────────────────────────────────────────┴───────────────┘
```

Scope:

1. The `Canvases/Index`, `Canvases/Show` and `Questions/Index` pages, with the props from 3.8, the polling and the page side of the bridge from 3.6:
   - `ask` opens "new question" with the `label`;
   - `open` opens the thread of that anchor;
   - clicking a question sends `focus`, or offers "open v{n}" if `located` is `false`;
   - `badges` is recalculated from the props on each update.
2. Forms with the Inertia `<Form>`.
3. Remove the Welcome page from the front end: page, folder and images. Fonts in `app.html`.
4. In stage 1, run `npm run types:check` and the lint only on your files. **Do not run `npm run build`**: it belongs to agent B in this stage.

**Expected behavior.**

```gherkin
Feature: Canvas list
    Scenario: Search narrows instantly
        Given the page has canvases "Stand-up Dec 1" and "Kickoff Acme"
        When I type "kick" in the search
        Then only "Kickoff Acme" is shown

    Scenario: New canvas appears without reload
        Given the page is open
        When the agent publishes a new canvas
        Then within 10 seconds the new card appears

    Scenario: Empty state
        Given no canvas exists
        Then I see "No canvases yet." with a hint to ask the agent
```

```gherkin
Feature: Ask from the viewer
    Scenario: Ask from the canvas
        Given I am on "/c/2026-12-01-standup"
        When the iframe posts {type:"ask", anchor:"/frames/5/body/0/items/2", label:"SCO-112"}
        Then the panel shows "New question" with "SCO-112"
        When I submit "why does it have no owner?"
        Then the question shows as "open" and the iframe receives the new badges

    Scenario: Question from another version
        Given a question with located false
        When I click it
        Then I see "This item does not exist in this version" and a link to "?v=<version_number>&q=<id>"

    Scenario: Old version banner
        When I open "?v=1" and the latest is 3
        Then a banner says "You are viewing v1 of 3" with a link to the latest
```

### Stage 1D · Skill (agent D)

**Context.** The skill becomes a client of the daemon. It does not render or write canvas files; it **thinks through the content** (the "shallow content" was the biggest pain), writes the `canvas.json` to a draft and talks to the MCP. The blocks, the engine and the schema live on the server (`~/dev/canvas`, which moves to another folder later).

Scope:

1. `SKILL.md`, in the format of the `writing-great-skills` skill:
   - a description with triggers ("infinite canvas", "organize this in a canvas", "build a canvas of …", "answer my canvas questions");
   - the create flow: raw material → analysis → `canvas_catalog` → draft in `/tmp/canvas/<slug>/canvas.json` → `canvas_validate` → `canvas_publish` → `canvas_check(frames: true)` → read each screenshot → fix and publish again until the check is clean → deliver the URL;
   - the reply flow: `canvas_questions(status: "open")` → go to the source → `canvas_answer`, and publish again if the canvas changes;
   - what to do if the MCP does not respond: tell the user to run `systemctl --user status overthinking-canvas`.
2. `references/method.md`: how to avoid shallow content (see the handoff in the server `CLAUDE.md`, step A.7).
3. `references/meeting.md`: the meeting recipe.
4. `references/adding-blocks.md`: how to create a block, with the path of each file on the server (3.5), the rebuild (`npm run build`, `cargo build --release`) and `systemctl --user restart overthinking-canvas`.
5. `references/layout.md`: the layout traps from the handoff (zoom, link label, rows).

**Expected behavior.**

```gherkin
Feature: Canvas skill
    Scenario: Triggering
        When I say "build a canvas of today's stand-up"
        Then the skill loads and its first step asks for the rawest material available

    Scenario: Publishing loop
        Given the draft has a validation error
        Then the skill fixes the draft and calls canvas_validate again before canvas_publish

    Scenario: Answering
        When I say "answer my canvas questions"
        Then the skill calls canvas_questions with status "open" and answers each with canvas_answer
```

### Stage 2 · MCP, check and daemon (agent E)

**Context.** With the actions (1A) and the engine (1B) ready, these parts are still missing: the agent entry point (MCP), the visual check (the old `check.mjs`, now inside the daemon) and the service that starts with the PC.

Scope:

1. `POST /api/mcp`, as in 3.9, calling the actions from 1A.
2. `canvas_check`: headless Chromium in parallel against `APP_URL/c/{slug}/view?v=N&check=1`.
   - Reads `data-report` with `--dump-dom`.
   - Makes the screenshots `overview` (1600×1000), `thumb` (1200×750, `#thumb`), `mobile` (390×844, `#lista`) and one per frame (`#<id>`), in `storage/app/checks/{slug}/v{n}/`.
   - Copies the thumbs to `storage/app/thumbs/{slug}.png` and `{slug}.dark.png` and writes them to `canvases.thumb_path` and `thumb_dark_path`. `canvases:thumbnails` takes them again for every canvas.
   - Catches the JS errors on stderr.
   - Problems: zoom < 0.12; aspect ratio outside 0.9 to 2.6; `overlaps`, `overflow` and `cut_labels`; a JS error.
   - After each `publish`, it makes only the thumb, in the background.
3. `scripts/install.sh`:
   - `npm run build` and `cargo build --release`;
   - the unit `~/.config/systemd/user/overthinking-canvas.service`, with `WorkingDirectory`, `APP_BASE_PATH`, `ExecStartPre=… migrate --force`, `Restart=on-failure` and `WantedBy=default.target`;
   - `systemctl --user enable --now`;
   - `curl /up`;
   - print the `claude mcp add` command.
   - Also a `scripts/uninstall.sh` and a short `README.md`.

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

### Stage 3 · Integration (me)

1. Put it all together: `npm run build`, `cargo test`, start the daemon and send `minimal.json` through the MCP.
2. Port the Dec 1 stand-up through the skill flow itself:
   - the document stays in `storage/` and the transcript has `redact`;
   - the `canvas_check` screenshots must match the approved ones.
3. Test the viewer end to end with `agent-browser`: ask, answer through the MCP and resolve.
4. Update `CLAUDE.md` (the handoff goes out, the architecture comes in) and `AGENTS.md` (domain), and clean up the skill's `shell/`, `scripts/` and `schema.json`.

---

## 5. Rules for everyone

- **Framework docs:** the crate 0.1.2 has no `docs/`; read them at `https://laravel.com/rust/docs/0.x/<page>.md`. **Read them before you use an API.** The crate code is in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.1.2/`.
- **Project skills:** `.agents/skills/*/SKILL.md`.
- **No git.** No `git init`, `git add` or commit.
- **Comments:** almost none. Only for a "why" that is not obvious.
- **Text:** UI in English, no em dash (U+2014) and no graphic emoji.
- **Processes:** do not leave a server running in the background when you finish. Do not touch port 8090 if it is already in use; use another one (`SERVER_PORT=8091 cargo run`) to test.
- **Browser:** do not open the user's Chrome. Use headless Chromium (`/usr/bin/chromium --headless=new --disable-gpu --hide-scrollbars --no-first-run --user-data-dir=<tmp> --virtual-time-budget=6000 --window-size=W,H --screenshot=<png> URL`) or `agent-browser`.

## 6. References

- Visual reference: a hand-made kickoff canvas, an HTML file made by hand outside this repository.
- Parity benchmark: a real stand-up, made by hand and approved. It was ported to the new format and lives only in the local database and in `storage/app/seed/` (ignored by git), because it has client content.
- Original engine: the first version of the skill (`shell/` and `scripts/build.mjs`), now replaced by `resources/js/canvas/` and by the Rust validator.
- Product: `PRODUCT.md`.

---

## 7. Phase 2: charts and image board (2026-12-01)

Daniel's request: real charts and an image board for screenshots. His decisions:

- **Charts:** ApexCharts, because it draws in SVG and stays sharp at the canvas zoom.
- **Upload:** it comes from both sides, from the agent through the MCP and from him through the viewer (paste or drag).
- **Hosting:** images **always** go to WaifuVault, in his bucket (`WAIFUVAULT_BUCKET_ID` in `.env`).
- **Target:** each image has a description and points to a frame or item of the canvas, or to a URL.
- **Gallery:** the block is an image board on the canvas and a grid in reading mode. A click opens it in fullscreen, with ← → through all the images of the canvas.

The `chart` and `imageboard` blocks are already in `resources/canvas/schema.json`. **Read both entries, with `x-use` and `examples`: they are the contract.**

### 7.1 Architecture

```text
  AGENT                                     DANIEL (viewer)
    │ canvas_upload_image { path }            │ Ctrl+V · drag · "Add image" button
    ▼                                         ▼
  MCP ──► actions::images::upload ◄── POST /c/{slug}/images (multipart)
                 │  sha256 (dedup) · width/height · PUT multipart
                 ▼
        https://waifuvault.moe/rest/{bucket}  ──► { url, token }
                 │
                 ▼
        images table (sha256 unique, url, token, w, h, uploaded_by)
                 │
     agent:  puts { src: url, width, height, caption, points_to } in canvas.json and publishes
     viewer: actions::images::attach → new version (author me) with the item on the image board
```

### 7.2 Backend (agent A2)

| Part | Contract |
| --- | --- |
| Config | Section `waifuvault`: `WAIFUVAULT_URL` (default `https://waifuvault.moe/rest`) and `WAIFUVAULT_BUCKET_ID` (optional). Without a bucket, the PUT goes to `{url}`; with a bucket, to `{url}/{bucket}`. |
| `images` table | `id`, `sha256` unique, `url`, `token` nullable, `filename`, `mime`, `size`, `width`, `height`, `uploaded_by` (`me` or `agent`), `created_at` and `updated_at`. |
| `images::upload(bytes, filename, Author) -> Image` | Accepts png, jpeg, gif and webp, up to 20 MB. It checks the bytes, not the extension. Reads `width` and `height`. If the `sha256` already exists, it returns the stored image and does not upload again. The multipart PUT uses the `file` field and reads `url` and `token` from the JSON. A WaifuVault HTTP error becomes a readable error: `WaifuVault answered 5xx: …`. |
| `images::attach(canvas, base_version, item, target) -> Published` | Creates a new version from the **latest** version, with `author: me` and the note `image: <caption without markdown, up to 60>`. Target: (1) the `imageboard` block at `target`, if the anchor resolves and the `frame_id` matches (rule from 3.3); (2) if not, the first `imageboard` of the document; (3) if not, a new frame `images` (or `images-2`…) with the title "Images" and an `imageboard`, which goes into a new row of `layout.rows` when `rows` exists. |
| `POST /c/{canvas}/images` | Handler `canvas_images::store`, multipart: `file` (required), `caption` (required, up to 500), `version` (int), `target` (anchor, optional), `points_to_url` (http/https, optional), `points_to_anchor` (optional, resolves in the version), `points_to_label` (optional). Redirect to `/c/{slug}` (latest version) with the flash `image added`. Read `requests.md` (uploads) and `validation.md` (file rules). |
| MCP `canvas_upload_image` | `{ path }` → `{ url, width, height, sha256, reused }`, with `uploaded_by: agent`. It does not change any canvas. It goes into `tools/list`. |
| Validation | `points_to` needs exactly one of `frame`, `anchor` and `url` (error). A `points_to.frame` that does not exist gives an error in the same format as the links. A `points_to.anchor` that does not resolve gives an error. An `imageboard` item without `width`/`height` gives the warning `image without width/height: the layout can shift`. |
| Tests | A fake of the HTTP client (`client::fake()`, see `http-client.md`), **never** the real WaifuVault. They cover: upload with dedup, invalid type, the three `attach` targets, the multipart handler, the MCP tool and the `points_to` checks. |

### 7.3 Engine (agent B2)

- **Dependency:** `npm install apexcharts`. The `standalone.ts` entry stays **in a single chunk, without `imports`** (no dynamic import).
- **`chart`:**
  - converts the block into ApexCharts options: palette from the tokens (color names → hex), Geist and JetBrains Mono fonts, no toolbar, **no animation**, `y_format` with `{v}`, annotations, `x_type`, `stacked`, `horizontal`, type per series;
  - pie, donut and radialBar use `categories` as labels and the first series as values; `apex` goes on top with a deep merge;
  - all charts finish `render()` **before** the layout and `data-booted`, and are destroyed in `destroy()`;
  - correct tooltip with the world in `transform: scale`. If that is not possible, turn off the tooltip in canvas mode and keep it in reading mode;
  - the block gets `data-anchor`.
- **`imageboard`:**
  - `mural`: polaroids with a small, deterministic rotation from the index. `grid`: a straight grid;
  - the `img` comes out with `width` and `height` (aspect-ratio) and `loading="eager"`;
  - the caption accepts mini-markdown, and the "→ label" chip uses the frame title, the item label or the URL domain;
  - items with `data-anchor` at `/items/n`;
  - the engine waits for the images to load (4 s timeout) before the layout and `data-booted`. An image that failed becomes a placeholder and a warning in `report.warnings`.
- **Lightbox** (engine UI layer):
  - opens on a click on the image, in fullscreen, `object-fit: contain`, with caption, `points_to` chip and a "3 / 12" counter;
  - ← → (keys and buttons) go through **all** the images of the canvas in frame order;
  - Esc or a click on the background closes it;
  - the chip with `frame`/`anchor` closes the lightbox and calls `focus`; with `url`, it opens a new tab;
  - works in canvas, reading, mobile and embed. In reading mode, the `imageboard` becomes a grid (`repeat(auto-fill, minmax(220px, 1fr))`).
- **Bridge** (additions to 3.6, only in `embed`):

| From → to | `type` | Fields |
| --- | --- | --- |
| engine → page | `image` | `file` (File/Blob, structured clone), `target` (anchor of the `imageboard` under the pointer, or `null`) |
| engine → page | `picked` | `anchor`, `label`, `frame_id` |
| engine → page | `pick-cancel` | |
| page → engine | `pick` | (enters "point" mode) |

  - `image` fires with **Ctrl+V** when the clipboard has an image (the target is the `imageboard` under the last pointer position) and when you **drop** image files on the canvas (the target is the `imageboard` under the drop point). While dragging, an overlay "Drop to add to the image board" shows.
  - `pick` mode: the same as "ask", but the pill says "point here" and the outline is green. The click sends `picked`; Esc sends `pick-cancel`.
- **`minimal.json`:**
  - gets a frame with two `chart` blocks (`line` with an annotation and `donut`);
  - gets a frame with an `imageboard` of 3 **synthetic** images (make PNGs in headless Chromium with made-up content and upload them with the `canvas_upload_image` tool), with `width`/`height`, and a `points_to` to a frame, to an anchor and to a url;
  - the check stays clean.

### 7.4 Pages and skill (agent C2)

- **`Canvases/Show`:**
  - the `image` message opens "New image" in the panel, with:
    - preview (`URL.createObjectURL`);
    - required caption;
    - "Points to" (nothing, URL, or "Pick an item on the canvas", which sends `pick` and shows the chosen anchor when `picked` arrives);
    - multipart submit to `POST /c/{slug}/images` with `version` and `target`;
    - the state "Uploading to WaifuVault…";
  - an "Add image" button at the top, with `<input type="file" accept="image/*">` and `target: null`, for those who do not want to paste;
  - a validation error shows in the form.
- **Types** of the bridge updated in `resources/js/types/bridge.ts`.
- **Skill** (`~/.claude/skills/canvas/`):
  - `SKILL.md` and `references/` now cover `chart` (when to use it instead of `bars`/`stats`) and `imageboard`;
  - the image flow: `canvas_upload_image { path }` → item with `src`, `width`, `height`, `caption` and `points_to` → `canvas_publish`;
  - the warning: **a WaifuVault URL is public to anyone who has the link**.

### 7.5 Expected behavior

```gherkin
Feature: Charts
    Scenario: Line chart with a goal
        Given a chart block of type "line" with categories, two series, y_format "{v} ms" and an annotation y 800 "goal"
        When the canvas boots
        Then an SVG chart is drawn before data-booted
        And the y axis labels end in " ms" and a dashed line labeled "goal" crosses y 800

    Scenario: Sharp at zoom
        When I zoom the canvas to 300%
        Then the chart stays an SVG with no blur
```

```gherkin
Feature: Image board
    Scenario: Agent uploads and publishes
        Given a PNG at /tmp/canvas/x/login.png
        When the agent calls canvas_upload_image with that path
        Then the daemon PUTs it to WaifuVault once and returns url, width and height
        And calling it again with the same file returns reused true without a new PUT

    Scenario: Daniel pastes a screenshot
        Given I am on "/c/2026-12-01-standup" and the canvas has an imageboard in frame "evidence"
        When I hover the image board and press Ctrl+V with an image in the clipboard
        Then the panel shows "New image" with the preview
        When I write "Broken login" and choose "Pick an item on the canvas" and click frame "risks"
        And I submit
        Then a new version exists with author "me" and the item at the end of that image board
        And its points_to.anchor is the pointer of frame "risks"

    Scenario: No image board yet
        Given the canvas has no imageboard
        When I add an image
        Then the new version has a frame "images" with one imageboard holding the image

    Scenario: Fullscreen gallery
        Given two imageboards with 2 and 3 images
        When I click the second image of the first image board
        Then the lightbox shows "2 / 5" with its caption and chip
        When I press → three times
        Then it shows "5 / 5"
        When I click the chip pointing to frame "risks"
        Then the lightbox closes and the camera flies to "risks"

    Scenario: Reading mode
        When I switch to "Reading mode"
        Then each imageboard is a grid and clicking an image opens the same lightbox

    Scenario: Broken pointer is refused
        When a document has an image with points_to.frame "does-not-exist"
        Then publishing fails with "points_to.frame: frame \"does-not-exist\" does not exist"
```

## 8. Phase 3: spec review (2026-12-05)

Daniel's request: a place to review the specs of a product against its code and decide the scope, scenario by scenario. His decisions:

- **Specs live in the repository**, written first, in the layout of `docs/specs/README.md` and `docs/adr/0001-specs-per-module.md`. The daemon never reads a repository. The agent reads it and sends the files and the coverage through the MCP.
- **The verdict is per scenario:** In, Out (Backlog or Discard) or Doubt. A doubt is a question the agent answers.
- **The scope belongs to the product, the coverage to the repo.** One product can have several repos (a Laravel app and its Rust port). Each repo has its own checks.
- **Freezing the scope** stores a snapshot of tags (`@v1`, `@backlog`, `@discard`). The agent writes them into each `scenarios.feature` and commits.
- **The page** is its own route, not a canvas block. The mockup is the visual contract: `~/anyhow/obsidian/artifacts/overthinking-canvas-rs/2026-12-05-spec-validation-mockup-v2.html`.

### 8.1 Architecture

```text
  AGENT (canvas skill)                         DANIEL (browser)
    │ reads docs/specs/**, checks the code       │
    │ spec_check { product, repo, commit,        │ /t/{team}/specs               Specs/Index
    │   files[], coverage[] }                    │ /t/{team}/specs/{product}     Specs/Show (?repo=)
    ▼                                            ▼
  MCP ──► support::specs (parse + validate) ◄── POST .../decisions   (verdict per anchor)
                 │                               POST .../freezes    (snapshot of tags)
                 ▼
  spec_products ─┬─ spec_checks     (one row per check: repo, commit, parsed document, coverage)
                 ├─ spec_decisions  (one row per anchor: verdict, reason, note, answer)
                 └─ spec_freezes    (one row per freeze: release, tags)
    │
    │ spec_doubts / spec_answer    the agent answers doubts
    │ spec_scope                   the agent reads the last freeze and writes the tags
```

### 8.2 Tables

| Table | Columns |
| --- | --- |
| `spec_products` | `id`, `team_id` (cascade), `slug`, `name`, timestamps. Unique (`team_id`, `slug`). |
| `spec_checks` | `id`, `spec_product_id` (cascade), `repo`, `commit`, `stack` nullable, `document` JSON (the parsed specs and roles), `coverage` JSON (anchor to item), `warnings` JSON, timestamps. A check is never overwritten. |
| `spec_decisions` | `id`, `spec_product_id` (cascade), `anchor` (`CNV-01/S2`), `verdict` (`in`, `out`, `doubt`), `reason` nullable (`backlog`, `discard`), `note` nullable, `answer` nullable, `answered_at` nullable, timestamps. Unique (`spec_product_id`, `anchor`). |
| `spec_freezes` | `id`, `spec_product_id` (cascade), `release` (`v1`), `tags` JSON (anchor to tag), timestamps. |

### 8.3 Parser and validator (`src/support/specs/`)

Input: the files of one repo, as `{ path, content }`. A spec folder is the parent of a `spec.md`. `roles.md` is the file whose path ends in `docs/specs/roles.md`.

| Part | Contract |
| --- | --- |
| `spec.md` | Frontmatter `id`, `title`, `module`, `roles` (list), `depends_on` (list). Sections in order: `## Why`, `## Roles` (table Role, Can, Cannot; `;` splits items), `## Rules` (`- **RN-NN** text`), `## Flow` (each `### Kind` holds one mermaid fence), optional `## Out of scope` (list). |
| `scenarios.feature` | First tag is the spec id. `Feature:` title, then `In order to`, `As a`, `I want`. Each `Scenario:` has the tag line above it: `@S<n>`, `@RN-NN` refs, and an optional scope tag. Steps are `Given`, `When`, `Then`, `And`, `But`. |
| `roles.md` | Table Role, Who, How it is identified. |
| Errors (refuse the check) | A folder without both files. No frontmatter or a missing field. Sections missing or out of order. No mermaid diagram. A duplicate spec id. A duplicate `@S` in one feature. The first tag is not the spec id. A role not in `roles.md` (when `roles.md` is sent). |
| Warnings (stored, shown) | Fewer than 3 or more than 8 scenarios. A rule no scenario tags. A tag for a rule that does not exist. A `depends_on` id that is not in the check. Coverage for an anchor that does not exist. |

Each error and warning names the file and the spec id. The parsed document keeps, per spec: `id`, `title`, `module`, `folder` (repo-relative), `roles`, `depends_on`, `why`, `role_table` (`name`, `can[]`, `cannot[]`), `rules` (`id`, `text`), `diagrams` (`kind`, `source`), `out_of_scope[]`, `story` (`in_order_to`, `as_a`, `i_want`, or null), `scenarios` (`id`, `title`, `rules[]`, `tags[]`, `steps[]` of `keyword`, `text`), and `files` (`spec_md`, `feature`: the raw text). Plus `roles` (`name`, `who`, `identified_by`) and `roles_md` (raw text or null).

### 8.4 MCP tools

| Tool | Arguments | Result |
| --- | --- | --- |
| `spec_check` | `product` (slug), `product_name` (optional), `repo`, `commit`, `stack` (optional), `files[]` (`path`, `content`), `coverage[]` (`anchor`, `status`: `implemented`, `partial` or `missing`, `evidence[]` of `path`, `line`, optional `snippet` `{ start, lines[] }`, `note`), `dry_run` (optional) | Refused with `{ errors[] }`, or `{ product, repo, check, specs, scenarios, warnings[], url, doubts }`. Creates the product on first use. `dry_run` validates and stores nothing. |
| `spec_doubts` | `product` | The open doubts: `anchor`, spec and scenario titles, `note`, `answer`. |
| `spec_answer` | `product`, `anchor`, `answer` | Stores the answer and `answered_at`. Refused if the anchor has no doubt. |
| `spec_scope` | `product` | The last freeze (`release`, `created_at`, `tags[]` of `anchor`, `tag`) and, per repo, the `scenarios.feature` path of each spec from its latest check. `null` freeze if none. |

All tools are scoped to the caller's team, like the canvas tools.

### 8.5 Web routes (team group)

| Route | Handler | Answer |
| --- | --- | --- |
| `GET /t/{team}/specs` | `specs::index` | `Specs/Index` with `products[]`: `slug`, `name`, `repos[]` (`repo`, `commit`, `checked_at`), `specs`, `scenarios`, `decided`, `doubts`. |
| `GET /t/{team}/specs/{spec_product}` | `specs::show` | `Specs/Show`, props in 8.6. `?repo=` picks the repo; the default is the repo of the most recent check. |
| `POST /t/{team}/specs/{spec_product}/decisions` | `spec_decisions::store` | Body `anchor`, `verdict` (`in`, `out`, `doubt` or null to clear), `reason`, `note`. Upsert by anchor. A change of verdict clears `answer`. Redirect back. |
| `POST /t/{team}/specs/{spec_product}/freezes` | `spec_freezes::store` | Body `release`. Refused (422, error on `release`) while any doubt exists. Stores the tags of every scenario with In or Out. Redirect back with the flash `Scope {release} frozen`. |

Any member of the team can do all of this.

### 8.6 `Specs/Show` props

```ts
type Coverage = 'implemented' | 'partial' | 'missing';
interface Evidence { path: string; line: number | null; snippet: { start: number; lines: string[] } | null }
interface CoverageItem { status: Coverage; evidence: Evidence[]; note: string | null }
interface Decision { verdict: 'in' | 'out' | 'doubt'; reason: 'backlog' | 'discard' | null; note: string | null; answer: string | null; answered_at: string | null }
interface Props {
    product: { slug: string; name: string };
    repos: { repo: string; commit: string; stack: string | null; checked_at: string }[]; // latest check per repo
    repo: string;
    check: { repo: string; commit: string; stack: string | null; checked_at: string; warnings: string[];
             roles: { name: string; who: string; identified_by: string }[]; roles_md: string | null; specs: Spec[] };
    coverage: Record<string, CoverageItem>; // "CNV-01/S2" and "CNV-01/RN-03"
    decisions: Record<string, Decision>;   // scenario anchors only
    freeze: { release: string; created_at: string; tags: Record<string, string> } | null;
}
```

`Spec` is the parsed spec of 8.3. Modules are the distinct `module` values, in the order they first appear.

### 8.7 Page (`resources/js/pages/Specs/`)

Port the mockup to React with the app tokens and components (`SectionNav` gets a Specs entry, `Toast`, `ThemeToggle`). Three tabs:

- **Review:** sidebar of modules and specs with status dots and search; the spec with Why and story, Roles, Flow (mermaid, lazy import, themed from CSS variables, redrawn on `oc:theme`), Business rules with coverage, Out of scope, Scenarios with In, Out, Doubt; a rail with the tally, "what it means in code" and the doubts. Keys: J, K, I, O, D, C, N, Esc. Evidence opens a drawer with the snippet.
- **Scope:** totals, the matrix verdict by coverage, the freeze bar and modal (diff of tags per `scenarios.feature`), and one card per module.
- **Repository:** the tree of the checked repo (`roles.md` and each spec folder) with the raw `spec.md` and `scenarios.feature`, and the map of sections to the page.

A verdict posts with `preserveScroll` and `preserveState`, and updates the page at once without waiting for the answer.

### 8.8 Expected behavior

```gherkin
Feature: Spec review
    In order to decide the scope of a product against its code
    As a Member
    I want to review each scenario of each spec

    Scenario: The agent sends a check
        Given the repo "canvas" has 40 specs in docs/specs
        When the agent calls spec_check for the product "overthinking-canvas" with the files and the coverage
        Then the answer has specs 40 and a url
        And /t/{team}/specs lists "overthinking-canvas" with the repo "canvas"

    Scenario: A broken spec is refused
        When the agent sends a spec.md without "## Rules"
        Then spec_check is refused with an error that names the file and the spec id
        And nothing is stored

    Scenario: Decide and freeze
        Given CNV-01/S1 is In and CNV-07/S8 is Out with the reason "backlog"
        And no doubt is open
        When I freeze the scope "v1"
        Then spec_scope returns "@v1" for CNV-01/S1 and "@backlog" for CNV-07/S8

    Scenario: A doubt blocks the freeze
        Given ENG-07/S3 is a Doubt with the note "tooltip under zoom?"
        When I freeze the scope "v1"
        Then the freeze is refused
        When the agent calls spec_answer for ENG-07/S3
        Then the scenario card shows the answer
```

### 8.9 As built (differences from 8.1 to 8.7)

- `spec_check` answers `doubts` as a list with the shape of `spec_doubts`, plus `dry_run`. On a dry run, `check` and `url` are null.
- Each spec also has `background`: the steps of the feature's `Background:`. The page shows them above each scenario.
- Scenario `tags` keep the `@` and hold only tags other than `@S` and `@RN`; `rules` has no `@`.
- `Examples:` tables, step tables and doc strings are kept as text on the step above them.
- More parser errors: a scenario without `@S<n>`, a malformed rule line, an unknown `##` section, no `Feature:` line, `roles` or `depends_on` not an inline list, and malformed coverage.
- Out without a reason is stored as `backlog`. A decision anchor is checked by format only. An unknown `?repo=` is a 404. A later `spec_check` with `product_name` renames the product.
- `spec_scope` answers `{ product, freeze: { release, created_at, tags[] } | null, repos[]: { repo, commit, features[]: { spec, path } } }`.
- The production server reads the Vite manifest at start: after `npm run build`, restart it (`scripts/install.sh` does both).

## 9. Phase 4: spec timeline (2026-12-05)

Daniel's request: see how the product was built, step by step. Which days brought which specs, which specs changed, and which days had which decisions. His decisions:

- **The date is in the folder name, as in a Laravel migration:** `docs/specs/2026_12_01_181406_publish-canvas-version/`. `ls` sorts by date. The spec id (`CNV-01`) stays the anchor, so a renamed folder breaks no decision.
- **A spec stays one living document.** A change adds a line under a new `## History` section. A spec never splits into delta folders.
- **The timeline shows three kinds of event:** a spec created or changed, a decision, and a check (coverage). Freezes are left out.
- **Backfill by code date:** each of the 45 specs gets the date and time of the commit that shipped its feature, not the day the spec was written. The specs module (SPC) was written before its code, so it keeps the date of `09c6df2`.
- **The mockup is the visual contract:** `~/anyhow/obsidian/artifacts/overthinking-canvas-rs/2026-12-05-spec-timeline-mockup.html` (real data of this repo).

Two facts drive the design:

- `spec_decisions` keeps one row per anchor and `decide()` overwrites it. The day of a past verdict is lost today. The timeline needs an append-only log.
- `spec_checks` is already append-only and dated, so coverage over time needs no new table.

### 9.1 Architecture

```text
  REPO                                AGENT                         DAEMON
  docs/specs/                         spec_check { files[] }        support::specs
  2026_12_01_181406_publish-…/  ───►  (paths carry the date)  ───►  parse: created_at from the folder,
    spec.md  (## History)                                           history[] from ## History
    scenarios.feature                                                     │
                                                                          ▼
                                       spec_checks.document  (Spec gains created_at + history)
  BROWSER                              spec_checks           (checked_at + coverage counts)
  POST .../decisions  ──► decide() ──► spec_decisions        (current verdict, as today)
                                   └─► spec_decision_events  (NEW: one row per change, never updated)
                                                                          │
  /t/{team}/specs/{product}?repo=&view=timeline  ◄── Specs/Show + timeline prop (lazy)
```

### 9.2 Folder name

```text
docs/specs/<YYYY>_<MM>_<DD>_<HHMMSS>_<slug>/
            2026_12_01_181406_publish-canvas-version/
```

- The time is the local time of the author, as `php artisan make:migration` writes it. Two folders with the same time sort by slug.
- The glob does not change: `**/docs/specs/*/spec.md` matches a dated folder.
- A folder without the prefix is a **warning** (`docs/specs/canvas-list: the folder has no date prefix`), so a repo can roll out the standard one module at a time. Its spec has `created_at: null` and the timeline puts it in "Undated".
- A prefix that is not a real date (`2026_13_40_…`) is an **error**.

### 9.3 `## History`

An optional last section of `spec.md`, after `Out of scope`:

```markdown
## History

- **2026-12-01** Created. S1-S8.
- **2026-12-01 22:17** Ask on touch by pressing and holding an item. S4.
- **2026-12-02 09:57** Added the Explore mode. Ask moves to Alt+click. S1, S2, RN-01.
```

- One line per change: a bold date (`YYYY-MM-DD` or `YYYY-MM-DD HH:MM`), then the text. The `S<n>` and `RN-NN` at the end are the anchors it touched.
- The first line is the creation and repeats the folder date.
- Errors: a date that is not real, dates out of order, a date before the folder date.
- Warnings: an `S<n>` or `RN-NN` that the spec no longer has (a removed scenario can still be cited, so this is never an error).

### 9.4 Table `spec_decision_events`

| Column | Notes |
| --- | --- |
| `id`, `spec_product_id` (cascade) | |
| `anchor` | `CNV-01/S2` |
| `verdict` nullable | `in`, `out`, `doubt`; null when the decision was cleared |
| `reason` nullable, `note` nullable | as on the decision |
| `kind` | `decided`, `cleared`, `answered` (the agent answered a doubt) |
| `user_id` nullable | null for the agent (`spec_answer`) |
| `created_at` | index (`spec_product_id`, `created_at`) |

The migration copies one `decided` event per existing decision, with its `updated_at`, so the log does not start empty.

### 9.5 Props

`Specs/Show` gets `view: 'review' | 'scope' | 'repository' | 'timeline'` in the query and one lazy prop, sent only for the Timeline tab:

```ts
interface TimelineEvent {
    at: string;                                   // ISO with offset
    kind: 'created' | 'changed' | 'decided' | 'cleared' | 'answered' | 'checked';
    spec: string | null;                          // CNV-01
    anchor: string | null;                        // CNV-01/S2 for decisions
    text: string | null;                          // history line or decision note
    refs: string[];                               // anchors of a history line
    verdict: 'in' | 'out' | 'doubt' | null;
    reason: 'backlog' | 'discard' | null;
    by: string | null;                            // user name, null for the agent
    check: { id: number; commit: string; implemented: number; partial: number; missing: number } | null;
}
interface Props { /* 8.6 */ timeline?: { events: TimelineEvent[]; undated: string[] } }
```

`created` and `changed` come from the selected check (its document). `checked` comes from every check of the selected repo. `decided`, `cleared` and `answered` come from `spec_decision_events` of the product. The events are sorted by `at`.

### 9.6 Page: Timeline tab

```text
  ┌───────────────────────────────────────────────────────────────────────────┐
  │ Review  Scope  Repository  [Timeline]                    canvas @ b2ff94a │
  ├───────────────────────────────────────────────────────────────────────────┤
  │ Module (All) accounts assets …     │ Events (Specs)(Changes)(Checks)(Decisions)
  │ ┌ 317 scenarios ┐ ┌ 4 days ┐ ┌ 88% implemented ┐ ┌ 1 decision ┐            │
  │ ┌ Scenarios specified ─────────────────────────────── As of Wed 02 10:31 ┐ │
  │ │ step line, one step per spec, crosshair + tooltip, scrubber (drag, ←/→) │ │
  │ │ lanes under it: Changes ◇  Checks ■  Decisions ●                       │ │
  │ └─────────────────────────────────────────────────────────────────────────┘ │
  │ ┌ Day log ───────────────────────────────┐ ┌ By module (as of) ─────────┐ │
  │ │ Tue 01 Dec  +24 specs · +177 scen.     │ │ engine   ████████   9 · 70  │ │
  │ │  18:14:06 0460e60 feat: publish …      │ ├ docs/specs/ (as of) ────────┤ │
  │ │    ● CNV-01 Publish a canvas version +7│ │ 2026_12_02_002220_team-acc… │ │
  │ │  22:17:31 ◇ ENG-03 Ask on touch… S4    │ ├ History of ENG-03 ──────────┤ │
  │ │ Fri 04 Dec  No spec, check or decision │ │ - **2026-12-01** Created.   │ │
  │ └────────────────────────────────────────┘ └─────────────────────────────┘ │
  └───────────────────────────────────────────────────────────────────────────┘
```

- The x axis is one column per day. A day without events is narrower and says so. Events in one day are spread in order, not by clock, because one commit can bring 3 specs at the same second.
- A click on a day header or a log row moves the scrubber there. A click on a spec opens it in Review.
- The chart has one series (scenarios), so no legend; the lanes carry their name. Decision dots use the verdict colors with the verdict in the tooltip and the log.
- The arrow keys move the scrubber with no animation. A hidden table lists every event for screen readers.

### 9.7 Steps

Each step is one commit.

#### Step 1: Parse the folder date and `## History`

**Context.** `support::specs::validate::read_spec` takes the folder as is, and `markdown.rs` knows five sections (`SECTIONS`). The `Spec` struct (`src/support/specs/mod.rs:61`) has no date. Files: `src/support/specs/{mod,markdown,validate}.rs`, `resources/js/types/specs.ts`, `tests/spec_parser.rs`.

```rust
// before: src/support/specs/mod.rs
pub struct Spec {
    pub id: String,
    pub folder: String,
    // ...
    pub out_of_scope: Vec<String>,
}

// after
pub struct Spec {
    pub id: String,
    pub folder: String,
    pub created_at: Option<String>,  // "2026-12-01T18:14:06", from the folder name
    // ...
    pub out_of_scope: Vec<String>,
    pub history: Vec<HistoryEntry>,  // { at, text, refs }
}
```

```rust
// before: src/support/specs/markdown.rs
const SECTIONS: [&str; 5] = ["Why", "Roles", "Rules", "Flow", "Out of scope"];

// after
const SECTIONS: [&str; 6] = ["Why", "Roles", "Rules", "Flow", "Out of scope", "History"];
const OPTIONAL_SECTIONS: [&str; 2] = ["Out of scope", "History"];
```

**Expected behavior.**

```gherkin
Feature: Dated spec folders
    In order to see when each spec entered the product
    As the agent
    I want the parser to read the date from the folder name

    Scenario: A dated folder
        Given the folder "docs/specs/2026_12_01_181406_publish-canvas-version"
        When the agent sends a spec check
        Then the spec CNV-01 has created_at "2026-12-01T18:14:06"

    Scenario: A folder without a date still passes
        Given the folder "docs/specs/canvas-list"
        When the agent sends a spec check
        Then the check is stored with the warning "docs/specs/canvas-list: the folder has no date prefix"
        And the spec CNV-03 has no created_at

    Scenario: A date that does not exist
        Given the folder "docs/specs/2026_13_40_000000_canvas-list"
        When the agent sends a spec check
        Then the check is refused with an error that names the folder

    Scenario: History out of order
        Given the History of CNV-07 has "2026-12-03" before "2026-12-01"
        When the agent sends a spec check
        Then the check is refused with an error that names CNV-07

    Scenario: History cites a removed scenario
        Given the History of ENG-03 cites "S9" and ENG-03 has no S9
        When the agent sends a spec check
        Then the check is stored with a warning about ENG-03 and S9
```

#### Step 2: Date the 45 specs (docs only)

**Context.** All 45 folders were written on 2026-12-05 in `docs/specs/`. The mapping from each spec to the commit that shipped its feature, and the 12 later commits that changed one, is in the scratchpad (`timeline_data.py`). Files: `git mv` of 45 folders, `## History` in the specs that changed, `docs/specs/README.md` (folder name and History), `docs/adr/0002-dated-spec-folders.md`, `skill/canvas/references/specs.md` (write a new spec with `date +%Y_%m_%d_%H%M%S`).

```text
before: docs/specs/explore-and-ask-click-modes/
after:  docs/specs/2026_12_01_181406_explore-and-ask-click-modes/
          spec.md  + ## History (created 12-01 18:14, touch 12-01 22:17, Explore 12-02 09:57)
```

**Expected behavior.**

```gherkin
Feature: Backfilled spec dates
    Scenario: Every folder is dated
        When the agent sends a spec check of this repo
        Then the check has 45 specs, 0 errors and 0 warnings
        And no spec has an empty created_at

    Scenario: Anchors survive the rename
        Given ACC-01/S1 was In before the rename
        When the agent sends a spec check after the rename
        Then ACC-01/S1 is still In
```

#### Step 3: Log every decision change

**Context.** `src/actions/specs/decisions.rs::decide` updates or deletes the row, and `doubts.rs` writes the answer in place. New migration `2026_12_06_100000_create_spec_decision_events_table.rs`, model `SpecDecisionEvent` in `src/models/`, and one `record()` call in `decide` and in the answer action. `decide` gets the acting user.

```rust
// before: src/actions/specs/decisions.rs
pub async fn decide(product: &SpecProduct, anchor: &str, verdict: Option<Verdict>, ...)

// after
pub async fn decide(product: &SpecProduct, user: &User, anchor: &str, verdict: Option<Verdict>, ...)
// ... and at the end of each branch:
record(product, anchor, EventKind::Decided, Some(verdict), reason, note, Some(user.id)).await?;
```

**Expected behavior.**

```gherkin
Feature: Decision log
    Scenario: A changed verdict keeps the old one in the log
        Given CNV-01/S2 is In since 2026-12-05
        When I mark CNV-01/S2 Out with the reason "backlog" on 2026-12-06
        Then the decision of CNV-01/S2 is Out
        And the log of CNV-01/S2 has "decided In" on 2026-12-05 and "decided Out (backlog)" on 2026-12-06

    Scenario: The agent answers a doubt
        Given ENG-07/S3 is a Doubt
        When the agent calls spec_answer for ENG-07/S3
        Then the log has an "answered" event with no user

    Scenario: Decisions from before the log
        Given ACC-01/S1 was In before the migration
        When the migration runs
        Then the log has one "decided In" event for ACC-01/S1 at its updated_at
```

#### Step 4: Timeline tab

**Context.** `Specs/Show` has three tabs (`components/specs/ViewTabs.tsx`). New `components/specs/Timeline.tsx` (chart, lanes, day log, by-module panel, folder list, History), the lazy `timeline` prop in `src/http/handlers/specs.rs`, the event builder in `src/actions/specs/timeline.rs`, and the pure functions (day columns, cumulative totals, as-of state) in `resources/js/lib/specs.ts` with tests in `specs.test.ts`.

**Expected behavior.**

```gherkin
Feature: Spec timeline
    In order to see how the product was built
    As a Member
    I want a timeline of specs, changes, checks and decisions

    Scenario: The product as of a date
        Given the check of "canvas" has 45 dated specs
        When I open the Timeline and move the scrubber to Wed 02 Dec 10:31
        Then the chart shows 263 scenarios in 37 specs
        And "By module" shows labs with 0 specs
        And the log rows after that time are dimmed

    Scenario: A day without events
        When I open the Timeline
        Then Fri 04 Dec is a narrow column that says "No spec, check or decision"

    Scenario: Filter by module
        When I pick the module "engine"
        Then the chart counts only engine scenarios
        And checks still show, because a check covers every module

    Scenario: Undated specs
        Given 3 specs of the check have no date prefix
        When I open the Timeline
        Then they are listed under "Undated" and are not on the chart

    Scenario: Keyboard
        Given the chart has focus
        When I press the right arrow
        Then the scrubber moves one event with no animation
```

#### Step 5: Docs

PLAN.md "As built", CLAUDE.md (Where things live: timeline), AGENTS.md domain line (dated folders, History, decision log), and the memory note of the spec standard.

### 9.8 As built (differences from 9.1 to 9.7)

- The 45 folders were renamed in step 1, with the parser, so that every commit passes `cargo test`. Step 2 added the History lines and the docs. A fix between them compares a history line with the folder date at the precision of the shorter one: a minute line (`18:14`) is not before a folder of `18:14:06`.
- A history time is stored to the minute, without seconds: `2026-12-02T09:57`.
- Eight specs got a History (14 change lines). CNV-02 has none: the translation warning belongs to ENG-04.
- There is no `view` query parameter. The tab stays remembered by the page, and the `timeline` prop is an Inertia optional prop: the page asks for it with `router.reload({ only: ['timeline'] })` when the tab opens and the prop is missing, so a decision made in Review shows when the reader comes back.
- `decide()` takes the acting user. A post that changes nothing logs nothing, and clearing an anchor without a decision logs nothing.
- The Timeline tab hides the sidebar. The chart counts the scenarios each spec has today, and the check tile is implemented over the scenarios that check covered.
- History refs accept a range (`S3-S8`) and drop repeats.

