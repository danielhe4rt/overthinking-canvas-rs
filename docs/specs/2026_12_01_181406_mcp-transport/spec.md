---
id: MCP-01
title: MCP endpoint, transport and error shape
module: mcp
roles: [Agent]
depends_on: [MCP-02]
---

## Why
The agent reaches every canvas through one MCP endpoint. It must answer a plain JSON-RPC message with plain JSON, so Claude Code can call a tool without a session or a stream. Each error must say who is at fault: a broken message is a protocol error, and a refused tool call goes back to the agent as a result it can read and fix. A page on another site must not reach the endpoint through the browser.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Send one JSON-RPC message per `POST /api/mcp`, call a tool without `initialize` first, read the reason of a refused call | Open an SSE stream, close a session, send a batch |

## Rules
- **RN-01** `POST /api/mcp` takes one JSON-RPC 2.0 message and answers with plain JSON, without SSE and without sessions; `tools/call` works without `initialize` first.
- **RN-02** `initialize` echoes the client protocol version when it is supported, else the newest one, with `serverInfo.name` "overthinking-canvas", `capabilities.tools`, and instructions that name the team.
- **RN-03** A notification, or any message without `method` and `id`, gets `202` with no body.
- **RN-04** `GET` and `DELETE` on `/api/mcp` get `405` with `Allow: POST`.
- **RN-05** A request with an `Origin` that is not the server's own address on 127.0.0.1 or localhost gets `403`.
- **RN-06** A message the server cannot read is a JSON-RPC error: invalid JSON and a batch get `400` with code `-32700` or `-32600`, an unknown method gets `-32601`, and an unknown tool gets `-32602`.
- **RN-07** A tool answers with JSON as text in `content[0].text`; a refused or failed call comes back as a result with `isError: true` and the reason in that JSON, never as a JSON-RPC error.

## Flow
### Flow
```mermaid
flowchart TD
  R["POST /api/mcp"] --> O{"Origin header present and foreign?"}
  O -- yes --> F403["403 Origin not allowed"]
  O -- no --> T{"Caller resolved? See MCP-02"}
  T -- no --> F401["401 with WWW-Authenticate"]
  T -- yes --> J{"Body is one JSON object?"}
  J -- "not JSON" --> E1["400, code -32700"]
  J -- "array" --> E2["400, code -32600"]
  J -- yes --> N{"Has method and id?"}
  N -- no --> A202["202, no body"]
  N -- yes --> M{"Method"}
  M -- "initialize, ping, tools/list" --> OK["200 with result"]
  M -- "tools/call" --> K{"Known tool?"}
  K -- no --> E3["200, code -32602"]
  K -- yes --> TR["200, content text, isError when refused"]
  M -- other --> E4["200, code -32601"]
```

### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant S as POST /api/mcp
  A->>S: initialize protocolVersion 2025-03-26
  S-->>A: 200 protocolVersion 2025-03-26, serverInfo, capabilities.tools
  A->>S: notifications/initialized
  S-->>A: 202 with no body
  A->>S: tools/call canvas_publish with arguments
  S-->>A: 200 result content text, isError when refused
```

## Out of scope
- What each tool does for its domain: publish, questions, images, export and check have their own specs.
- Who the caller is and which team it works in (MCP-02).
