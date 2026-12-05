---
id: ACC-08
title: Create and revoke agent tokens for a team
module: accounts
roles: [Member]
depends_on: [ACC-04, ACC-06, MCP-02]
---

## Why
On a server, the MCP cannot guess which team an agent works in. Each person creates a token for one team and gives it to Claude Code. Without a token per person and per team, an agent could publish into the wrong team, and a person who leaves would keep access.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Create tokens for a team they belong to, see and revoke their own | See or revoke the tokens of another person |

## Rules
- **RN-01** Any member creates a token for the current team with a name of up to 60 characters. The token belongs to the person and to that team.
- **RN-02** The plain token starts with `oc_` and is shown once, with the `claude mcp add` command. The database keeps only its SHA-256 and its last four characters.
- **RN-03** The Agent page lists only the person's own tokens for that team, with the name, the last four characters, the creation time and the last use, and shows the MCP address.
- **RN-04** Only the person who created a token revokes it, and it stops working at once. Another person gets a `404`.
- **RN-05** A token works only while its person is still a member of its team. Every call with it updates its last use.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor M as Member
  participant S as Server
  participant A as Agent
  M->>S: POST /t/acme/settings/agent name laptop
  S->>S: store sha256 and last four of oc_ token
  S-->>M: token shown once, with the claude mcp add command
  A->>S: POST /api/mcp with Authorization Bearer token
  S->>S: find token, check the person is still in acme
  alt valid
    S->>S: update last use
    S-->>A: tool result inside acme
  else unknown, revoked or person left
    S-->>A: 401
  end
  M->>S: DELETE /t/acme/settings/agent/7
  S-->>M: toast Token revoked
```

### State
```mermaid
stateDiagram-v2
  [*] --> shown_once: create
  shown_once --> active: page_left
  active --> active: agent_call
  active --> revoked: owner_of_token_revokes
  active --> revoked: person_leaves_team
  revoked --> [*]
```

## Out of scope
- How the MCP reads the token and scopes the tools. See MCP-02.
- Token scopes, read-only tokens and expiry dates.
- Seeing the tokens of other members as an admin.
