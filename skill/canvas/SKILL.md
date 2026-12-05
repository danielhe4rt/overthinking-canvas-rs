---
name: canvas
description: 'Infinite canvas on the overthinking-canvas daemon (local MCP): researches the material, publishes, checks the visuals, and answers the questions pinned to items. Use when Daniel asks for "canvas infinito" (infinite canvas), "organiza isso num canvas" (organize this in a canvas), "monta um canvas de …" (build a canvas of …), "transforma essa reunião/transcript em canvas" (turn this meeting/transcript into a canvas), "responde minhas perguntas do canvas" (answer my canvas questions), "o que eu perguntei no canvas" (what I asked in the canvas), "valida as specs" (check the specs), "roda o spec check" (run the spec check), "responde as dúvidas das specs" (answer the spec doubts) or "aplica o escopo congelado" (write the frozen scope).'
---

# canvas

You do the **research** and write the `canvas.json`. The `overthinking-canvas` daemon (`http://127.0.0.1:8090`) validates, versions, renders, checks the visuals, and stores the questions Daniel pins to items. Everything goes through its MCP tools (table in "Tools").

`<slug>` is always `<meta.date>-<meta.slug>`, the canvas key in the daemon. The draft lives in `/tmp/canvas/<slug>/`.

## Create a canvas

1. **Raw material.** Collect the most raw material that exists: the transcript, not the automatic notes; the issue and the PR, not someone's summary; the code, not its description. If Daniel did not give the material, ask for it now and say which one ("the .txt of the Meet transcript"). Read the main material in full.
   **Done when:** you have the list of sources, with the path or URL of each, and you read the main material from start to end.

2. **Research.** Follow all of `references/method.md`. If the material is a meeting, stand-up, or call, also read `references/meeting.md`.
   **Done when:** all items of the checklist at the end of `method.md` are checked.

3. **Frames.** Call `canvas_catalog` and pick the blocks by `x-use`. Then call `canvas_catalog { blocks: [...] }` with the chosen ones to read the fields and the `examples`. One frame, one question or **thesis**, and the title states the thesis ("O deploy de sexta depende de uma resposta", not "Status"). A number whose shape tells the story (trend, peak, proportion) goes in `chart`. 2 to 8 loose numbers go in `bars` or `stats`. Screenshots and visual evidence go in `imageboard`. A flowchart, state machine, dependency graph, or merge order goes in `flow`, and a data model in `entities`: give nodes and edges, the engine lays them out (`svg` by hand only for a drawing that is not a graph). Decisions with who, when, and state go in `decisions`; conditions checked per subject ("vai pushar amanhã?") go in `gates`. An agent under test (recorded cases, prompts, scores, what changed) goes in `agentlab`: read `references/agent-lab.md`. A status that repeats across blocks (DRAFT, MERGED) is declared once in the root `statuses` and explained with `legend`. Did you use `chart` or `imageboard`? Read `references/charts-and-images.md`. Plan widths and `layout.rows` with `references/layout.md`. No block fits and the `html` would repeat? Read `references/adding-blocks.md`.
   **Done when:** each frame has an `id`, a thesis title, and blocks; you read the `$defs` of each block you use; `layout.rows` covers all ids.

4. **Draft.** Call `canvas_list { query: "<meta.slug>" }`. If the `<slug>` already exists and is about a different subject, change the `meta.slug` (the same `<slug>` becomes a new version of that canvas). Write `/tmp/canvas/<slug>/canvas.json` (shape in "Document"). With a transcript, copy the raw file to `sources/transcript.txt` and cover all personal talk with `redact` (`references/meeting.md`).
   **Done when:** the file exists, the folder is named `<meta.date>-<meta.slug>`, and no personal passage is outside a `redact`.

5. **Validate.** `canvas_validate { path }`. Fix each error by its field path and call it again. Resolve the warnings too: owner not in `people`, em dash, `redact` that did not find the passage, `html` used.
   **Done when:** `ok: true`, `errors` is empty, and you can give a reason for each warning that remains.

5b. **Translate.** The team reads English. Call `canvas_validate { path, missing_translations: "en" }`: `missing` maps each pointer to the original text. Translate the values (keep markdown, `code`, ids, refs, names, dates and literal quotes as they are; no em dash) and merge them into `translations.en` of the draft. Call it again until `missing` is empty and the `translations.en` warning is gone. When you edit a published canvas, the texts you changed come back in `missing`: translate them again.
   **Done when:** `missing` is empty for `en`.

6. **Publish.** `canvas_publish { path, note }`, with a `note` that says what the version is ("primeira versão", "corrige overflow em riscos").
   **Done when:** the response has `slug`, `version`, and `url`.

7. **Check.** `canvas_check { slug, frames: true }`. Open **each** screenshot with Read: `overview`, `mobile`, and all of `frames`. Fix the draft with the table in `references/layout.md` and with what you saw, and go back to step 5. Each loop publishes a new version. This is expected.
   **Done when:** `ok: true`, `problems` is empty, and you read all screenshots of the last version without finding cut text, an empty frame, a broken block, or an unreadable SVG. If the document is correct and the defect stays, the defect is in the engine: stop and report it to Daniel with the `report`.

8. **Deliver.** Reply with the `url` that `canvas_publish` returned (`<server>/t/<team>/c/<slug>`), the same URL with `?lang=en` for the team, the version, the thesis in two to four lines, and the list of what is not verified. Offer in one line to publish on claude.ai. If Daniel accepts: `canvas_export { slug }` and the Artifact tool with `file_path` equal to the returned `path` (it stays private).
   **Done when:** the message has the URL, the version, and the list of what is not verified.

## Answer questions

1. `canvas_questions { status: "open" }`, with `slug` if Daniel talked about only one canvas. Empty list: say so and stop.
   **Done when:** you have the list and you know which canvas each question belongs to.

2. For each question, read `body`, `label`, `frame_title`, the `item` (the snapshot of what he clicked, in the `version_number` where he asked), and the thread in `replies`: if he replied later, the question is his last message. Go to the source of the item: its `refs` (transcript passage, issue, PR, file) and anything else the research requires (`references/method.md`). Do you need the frame around it? `canvas_get { slug, version: version_number }`.
   **Done when:** each question has an answer with concrete refs, or a "not found" that says where you searched.

3. If the answer changes the canvas, edit it (section below) and keep the new version. Then, for each question: `canvas_answer { question_id, body, version }`, with `version` only when the answer became a version. The `body` starts with the answer, gives the refs (`00:14:25`, `ACME-12`, `#34`), and says what changed ("corrigi na v3: ...").
   **Done when:** each question in the list from step 1 got a `canvas_answer`, and Daniel got a summary with the `label`, the short answer, and the new version of each one.

## Check specs

Read `references/specs.md` and follow it. It covers three jobs: check a repository against its specs (`spec_check`), answer the doubts Daniel left on scenarios (`spec_doubts`, `spec_answer`), and write the frozen scope into the repository (`spec_scope`).

## Add images

1. **Check.** Open each image with Read and apply the WaifuVault rule (Rules) and the checklist in `references/charts-and-images.md`.
   **Done when:** you looked at each image, and none shows a secret, personal data, or client content that Daniel did not ask for.

2. **Upload.** `canvas_upload_image { path }` for each one.
   **Done when:** you have the `url`, `width`, and `height` of each image.

3. **Put in the canvas.** Each image becomes an `imageboard` item: `{ src: url, width, height, caption, points_to }`. The `caption` says what the image proves. `points_to` leads to a `frame`, an `anchor`, or a `url`. On a published canvas, start from `canvas_get` (section "Edit"). Then do steps 5 to 7 of "Create".
   **Done when:** the new version is published and the frame screenshot shows the images with captions.

## Edit a published canvas

`canvas_get { slug, write_to: "/tmp/canvas/<slug>/canvas.json" }`, edit, and follow steps 5 to 7 of "Create". `canvas_get` writes only the document: if it has `sources.transcript`, put the raw transcript in `sources/` again (the same file, with the same `redact`) before you validate. If the raw file does not exist anymore, tell Daniel before you publish.

A question is pinned by position (`/frames/3/body/1/items/2`) and by the frame `id`. To keep it on the correct item:

- keep the `id` and the position of each frame in `frames`. A new frame goes at the end of `frames`, and its place on the canvas comes from `layout.rows`;
- new blocks and items go at the end of the array;
- fix an item in place (or mark it `~~struck~~`) instead of deleting or reordering it: deleting shifts the neighbors, and an old question can show up pinned to the wrong item.

## Document

The server schema rules. `canvas_validate` gives the path of each error. `canvas_catalog` covers the blocks, and the root is this:

| Key | Shape |
| --- | --- |
| `meta` | `slug` (kebab, no date), `title`, and `date` (`YYYY-MM-DD`, the date of the material) are required. `summary` is the thesis in one sentence and goes to the list card. `kind` (`meeting`, `kickoff`, `study`, `report`, `plan`, `retro`), `project`, and `tags` feed the filters. |
| `people` | `{ "<id>": { name, color, full?, initials?, role?, aliases? } }`. `aliases` are the exact names in the transcript. The id `none` is reserved for "No owner". |
| `refs.patterns` | `[{ match, url, kind }]`: `match` is a regex for the full token, `url` takes the placeholders that `canvas_catalog` documents for `refPattern` (the whole token and each regex group), `kind` is `issue`, `pr`, or `link`. |
| `sources.transcript` | `{ file, format: "meet" \| "json", redact: [{ from, to, note }], note }`. `file` is relative to the folder of `canvas.json`. |
| `frames` | `[{ id, title, body: [blocks], band?, width?, badge?, nav?, owner? }]`. The order is the reading order. |
| `links` | `[{ from, to, label }]`, between frame ids. |
| `layout` | `{ rows: [[ids]], gap }`. |
| `tour` | ids, or `{ frame, from, to, label }` for a slice of a wide frame. |
| `translations` | `{ "en": { "<pointer>": "<text>" } }`: the same canvas in another language, text by text, with the same anchors. `meta.lang` is the language of the document (default `pt`). The reader switches in the PT/EN bar; a link with `?lang=en` opens in English. |

Formats the blocks use:

- **md**: `**bold**`, `` `code` ``, `==highlight==`, `~~struck~~`, `[label](url)`.
- **refs**: tokens separated by spaces (`"00:06:50 ACME-12 #34 src/app.rs:108"`) or a list of strings and `{ label, url }`. `HH:MM:SS` opens the transcript at the passage, a token that matches `refs.patterns` becomes a link, and the rest becomes a tag.
- **color**: `ink`, `red`, `mint`, `navy`, `blue`, `yellow`, `purple`, `orange`, `teal`, `gray`, `pink`, `brown`, a person id, or `#hex`.
- **owner**: an id from `people` or `none`. Connects the item to the owner filter.
- **detail**: `{ title?, body, refs? }` on an item (flow node, entity table or column, decision, card, risk, event, and the other items `canvas_catalog` lists with it). Daniel clicks the item in Explore mode and reads it in the panel. Put there what you found and did not fit on the canvas: the reasoning, the full quote, the code path, the history. `body` is md, and a blank line starts a paragraph. Leave it out when you have nothing more: an item without `detail` is not clickable.

## Tools

| Tool | Input | Output |
| --- | --- | --- |
| `canvas_catalog` | `{ blocks? }` | compact catalog; with `blocks`, the full `$defs` of each one, with `examples` |
| `canvas_validate` | `{ path?, document?, base_dir? }` | `{ ok, errors[], warnings[] }`, without saving |
| `canvas_publish` | `{ path?, document?, base_dir?, note? }` | `{ slug, version, url, warnings[] }`, or `isError` with `errors[]` |
| `canvas_lab_append` | `{ slug, lab, add: { variants?, cases?, runs?, cutoffs? }, note, base_version? }` | adds to an `agentlab` block and publishes the next version: `{ slug, version, url, warnings[], changes }` |
| `canvas_list` | `{ query?, kind?, project? }` | canvas summaries |
| `canvas_get` | `{ slug, version?, write_to? }` | the document (or the written path) and the versions |
| `canvas_questions` | `{ slug?, status? }`, status `open`, `answered`, `resolved`, or `all` | questions with `anchor`, `frame_id`, `frame_title`, `label`, `item`, `version_number`, `replies`, and `url` |
| `canvas_answer` | `{ question_id, body, version? }` | saves the answer (author `agent`) and marks it `answered` |
| `canvas_check` | `{ slug, version?, frames? }` | `{ ok, problems[], warnings[], report, screenshots: { overview, thumb, mobile, frames } }` |
| `canvas_export` | `{ slug, version?, destination?, write_to?, lang? }` (`lang: "en"` opens in English for whoever has not picked a language), destination `local`, `link`, or `waifuvault` | `{ path }` on disk, a signed `{ url }` that works for one hour, or the WaifuVault `{ url }` |
| `canvas_upload_image` | `{ path }` or `{ data, filename }` (base64), PNG, JPEG, GIF, or WebP | `{ url, width, height, sha256, reused }`. Uploads to the team's WaifuVault bucket and does not change any canvas |
| `spec_check` | `{ product, product_name?, repo, commit, stack?, files[]: { path, content }, coverage[]: { anchor, status, evidence[]: { path, line, snippet? }, note? }, dry_run? }` | `{ product, repo, check, specs, scenarios, warnings[], url, doubts }`, or `isError` with `errors[]`. Read `references/specs.md` first |
| `spec_doubts` | `{ product }` | open doubts: `anchor`, spec and scenario titles, `note`, `answer` |
| `spec_answer` | `{ product, anchor, answer }` | saves the answer to a doubt |
| `spec_scope` | `{ product }` | the last freeze (`release`, `tags[]`) and the `scenarios.feature` path of each spec per repo |

Every tool works inside one team: the team of the token, or, on the local daemon without a token, `MCP_LOCAL_TEAM` (else the oldest team). The same slug in two teams is two canvases.

Send `path`, not `document`: the transcript resolves from the folder of `canvas.json`. The response of each tool is JSON in text. In Claude Code the names arrive as `mcp__<server>__canvas_*`. If they show up only as names (deferred), load them with `ToolSearch` before you call them.

## Remote server

When the MCP address is not `127.0.0.1` (a deployed server, `MCP_LOCAL_FILES=false`), the server cannot read your files:

- `canvas_validate` and `canvas_publish`: send `{ document, transcript?, note? }`. `transcript` is the text of the file that `sources.transcript.file` points to. `path` and `base_dir` are refused.
- `canvas_get` returns `document` and the stored `transcript` inline. Write them to `/tmp/canvas/<slug>/` yourself to edit.
- `canvas_check` returns the screenshots as images in the answer (overview, mobile, and up to 12 frames).
- `canvas_export` defaults to `destination: link`, a signed URL that works for one hour.
- `canvas_upload_image`: send `{ data: <base64>, filename }`, up to 10 MB.

Daniel creates the token in the team settings, under Agent, which shows the `claude mcp add --transport http ... --header "Authorization: Bearer oc_..."` command.

## If the MCP does not respond

1. `claude mcp list`: is the canvas server registered and connected? If not, Daniel registers it with the `claude mcp add` that the server's `scripts/install.sh` prints. It applies from the next session.
2. `curl -fsS http://127.0.0.1:8090/up`: does the daemon respond?
   A `401` from `/api/mcp` means no team: on the local daemon, Daniel creates an account at `/register` and runs `overthinking-canvas teams:adopt <email>`; on a remote server, the token is missing, revoked, or its owner left the team.
3. `systemctl --user status overthinking-canvas`: if it is `inactive`, run `systemctl --user start overthinking-canvas` once and repeat step 2. If it is `failed` or does not start, show Daniel the last lines of `journalctl --user -u overthinking-canvas -n 30` and stop.

Daemon up but without the tools in this session: call the same endpoint over HTTP.

```bash
curl -fsS http://127.0.0.1:8090/api/mcp \
  -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"canvas_validate","arguments":{"path":"/tmp/canvas/2026-12-01-retro/canvas.json"}}}' \
  | jq -r '.result.content[0].text'
```

Only the daemon makes the canvas HTML. While it is down, leave the draft ready in `/tmp/canvas/<slug>/` and tell Daniel what is missing.

## Rules

- The deliverable is the link. The visual check is `canvas_check`. The browser stays with Daniel.
- The canvas lives in the daemon and does not go through `artifact-path` (Daniel's decision on 2026-12-01).
- Canvas text is in pt-BR (Daniel reads canvases in Portuguese), direct, with no em dash "—" and no emoji (`/home/danielhe4rt/anyhow/WRITING.md`). A literal quote stays in its original language.
- Client content stays on the machine: claude.ai gets the export only when Daniel accepts.
- **A WaifuVault URL is public to anyone with the link.** Upload only images without credentials, tokens, secrets, or personal data. Upload a screenshot with client content only when Daniel asked for that image.
- The tracker and the repository are read-only: comment on, move, or edit an issue or PR only on explicit request.
