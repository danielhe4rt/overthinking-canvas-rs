# overthinking-canvas

> I ask the agent for a canvas. It sends a JSON. I open the browser and the canvas is there, with every change saved. No server to spin up, no command to remember, no infra to think about.

---

## 1. The problem

Today every canvas I use (stand-up, kickoff, study, report) is an HTML file the agent builds by hand. It works, but:

- **It's slow.** Every canvas starts from scratch.
- **The look changes.** One comes out nice, the next one comes out "blueprint" and looks awful.
- **The content is shallow.** The agent summarizes the summary instead of going to the source.
- **The layout breaks.** Tiny overview, cut-off labels, frames on top of frames.
- **It's a loose file.** I have no history, I don't know what changed between one version and the next, and I have nowhere to ask "where did this come from?" right on the item that raised the doubt.

Here's the thing: the problem is not generating HTML. The problem is that **there is no place** where the canvases live, get validated and keep their history.

---

## 2. Who it's for

For me. One user, one machine, `localhost`.

The agent (Claude Code) generates the content, through the `canvas` skill. I'm the one who reads, navigates and asks.

---

## 3. The idea

The skill only delivers **a JSON**. Everything else lives in a **daemon**: a single Rust binary with the HTTP server, the Inertia app and a local MCP. It starts with the PC and sits there, waiting.

```text
  ┌──────────────┐   canvas.json    ┌───────────────────────────────────────┐
  │  agent       │ ───────────────► │  overthinking-canvas (Rust binary)    │
  │  canvas skill│   MCP or HTTP    │                                       │
  │              │ ◄─────────────── │   validate ──► save version ──► serve │
  └──────────────┘   ok or errors   │                                       │
                                    │   ┌──────────┐  ┌─────────────────┐   │
                                    │   │ local MCP│  │ Inertia app     │   │
                                    │   └──────────┘  │ list · viewer   │   │
                                    │                 │ history         │   │
                                    │                 └────────┬────────┘   │
                                    └──────────────────────────┼────────────┘
                                                               │ localhost
                                                         ┌─────▼─────┐
                                                         │    me     │
                                                         └───────────┘
```

---

## 4. What it does

1. **Receives and validates.** The agent sends the JSON over MCP or HTTP. If the JSON doesn't match the schema, the agent gets the error right away, with the field path, and fixes it on its own.
2. **Shows.** The canvas viewer is a page of the Inertia app itself, with the same look as a hand-made kickoff canvas (dotted paper, frames with a colored band, pan, zoom, tour, minimap).
3. **Asks on the item.** I click an item (a frame, a block, an action, a timeline row) and write my question right there. The question stays **pinned to the item**, with the canvas version where I asked it. So when the agent picks up the question later, it knows EXACTLY what I'm talking about.
4. **Saves EVERYTHING.** Every version of the JSON is kept. Every question, every reply and every change that came out of them too.
5. **Fast lookup.** A canvas list with search and filters (type, project, tag, person). Inside each canvas, the version history and the questions per item, without digging through folders for files.
6. **Talks to the agent.** The local MCP exposes the basics: validate, create or update a canvas, read, list, see the open questions (with the item and its context) and reply.
7. **Exports.** Any version comes out as a self-contained static HTML file, to publish on claude.ai or send to someone.
8. **Starts on its own.** It boots with the PC as a user service. No Postgres, no Redis, no "run this first".

---

## 5. How I use it

```text
  ME                                   SYSTEM
   │                                      │
   │  "build me a stand-up canvas"        │
   │ ───────────────────────────────────► │  agent: canvas skill
   │                                      │  MCP: validate(canvas.json)
   │                                      │  error at frames[3].blocks[1] ✗
   │                                      │  agent fixes it, sends again ✓
   │                                      │  daemon: saves version 1
   │                                      │
   │   "http://localhost:XXXX/c/..."      │
   │ ◄─────────────────────────────────── │
   │                                      │
   │  I click the action "SCO-112"        │
   │  "why does this have no owner?"      │
   │ ───────────────────────────────────► │  daemon: saves the question
   │                                      │  item: frame=actions, block=actions[2]
   │                                      │  version: 1 · status: open
   │                                      │
   │  "answer my questions"               │
   │ ───────────────────────────────────► │  MCP: open questions + item
   │                                      │  agent goes to the source (transcript,
   │                                      │  Linear, code) and replies
   │                                      │  if the canvas changed: saves version 2
   │                                      │
   │   ┌──────────────────────────────┐   │
   │   │ SCO-112 · 1 question         │   │
   │   │  me: why no owner?           │   │
   │   │  agent: at minute 14 the ... │   │
   │   │  answered in v2              │   │
   │   └──────────────────────────────┘   │
```

---

## 6. What it is NOT

- **Not multi-user.** No login, no account, no permissions.
- **Not cloud.** It runs on `localhost`. Client content never leaves my machine.
- **Not a Miro.** The agent builds the canvas; I read, navigate and ask. Dragging frames around is a detail, not the product.
- **Not a chat.** The question doesn't turn into a loose conversation: it lives on the item and comes back answered right there.
- **No external infra.** If it needs a database, it's a local file that ships with it.

---

## 7. How I know it worked

- I turn on the PC, ask for a canvas and open the link. I did NOTHING before.
- The agent never hands me an invalid canvas: the error goes back to it, not to me.
- Every new canvas has the same look and the layout doesn't break.
- I find any old version or question in a few seconds.
- Every question I ask reaches the agent with the item and the version, and I don't have to explain it again.

---

## 8. Decisions

- **Proposed change = question pinned to the clicked item.** That's what gives me context later.
- **The static HTML stays**, but as an export. The real viewer is the Inertia app.

---

## 9. Open questions

- **An item that disappeared.** If the new version removes the item where I asked, the question stays visible in the old version and in a list on the canvas. Is that enough?
- **Fixed address.** Which port and which local name (`localhost:XXXX`, `canvas.test`)?
