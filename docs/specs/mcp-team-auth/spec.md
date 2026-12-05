---
id: MCP-02
title: Team token auth and scoping for the MCP
module: mcp
roles: [Agent, Member]
depends_on: [ACC-08]
---

## Why
Each MCP call reads and writes the canvases of one team. The server must know which team before any tool runs, or an agent could publish into another team or read its questions. On a deployed server a team token is the only proof; on the local daemon the agent runs on the same machine and may call without one.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Call every tool for the team of its token, or for the local team on the local daemon | Read or write a canvas, question or image of another team; name a server file when it is remote |
| Member | Give the agent a token of a team the member belongs to | Keep a token working after the member leaves the team |

## Rules
- **RN-01** A request with `Authorization: Bearer <token>` speaks for the team and the user of that token.
- **RN-02** With local mode off, a request without a token or with an unknown token gets `401` with `WWW-Authenticate: Bearer realm="overthinking-canvas"` and a hint to create a token.
- **RN-03** A revoked token, or a token whose user left the team, gets `401`.
- **RN-04** In local mode, a request without a token speaks for the team `MCP_LOCAL_TEAM`, else the oldest team; with no team at all it gets `401`.
- **RN-05** Every tool works only inside the caller team: a canvas or a question of another team does not exist for it, and the same slug in two teams is two canvases.
- **RN-06** A remote agent cannot name a file on the server: `path`, `base_dir` and `write_to` are refused, and `tools/list` shows the inline fields instead.
- **RN-07** Every URL a tool returns carries the team: `/t/{team}/c/{slug}`.

## Flow
### Flow
```mermaid
flowchart TD
  R["POST /api/mcp"] --> B{"Bearer token sent?"}
  B -- yes --> V{"Token found, not revoked, user still a member?"}
  V -- yes --> C["Caller: token team and user, last_used_at updated"]
  V -- no --> U["401 Bearer realm overthinking-canvas"]
  B -- no --> L{"MCP_LOCAL_FILES is true?"}
  L -- no --> U
  L -- yes --> T{"MCP_LOCAL_TEAM set and found, else oldest team?"}
  T -- "team found" --> LC["Caller: local team, no user, files allowed"]
  T -- "no team" --> U
  C --> S["Tools query only caller.team"]
  LC --> S
```

### Sequence
```mermaid
sequenceDiagram
  participant A as Agent with token of team acme
  participant S as MCP endpoint
  participant DB as SQLite
  A->>S: tools/call canvas_publish, document slug acme-kickoff
  S->>DB: resolve token hash to user and team acme
  S->>DB: save canvas under team acme
  S-->>A: url http://127.0.0.1:8090/t/acme/c/2026-12-01-acme-kickoff
  A->>S: tools/call canvas_get slug 2026-12-01-standup of team studio
  S->>DB: look up the slug inside team acme only
  S-->>A: isError, the canvas does not exist. See canvas_list.
```

## Out of scope
- Creating, listing and revoking tokens in the team settings page (ACC-08).
- Team membership, invitations and roles.
