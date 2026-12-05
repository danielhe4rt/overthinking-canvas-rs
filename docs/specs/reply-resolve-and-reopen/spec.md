---
id: QST-03
title: Reply, resolve and reopen a question
module: questions
roles: [Member, Agent]
depends_on: [QST-01]
---

## Why
A question is a short thread on one item, not a chat. Its status tells who must act next: the agent on an open question, the person on an answered one, nobody on a resolved one. Without clear states, the agent answers the same question twice, or a follow-up of the person gets lost.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Reply to a question of their team, resolve it and reopen it | Change a question of another team |
| Agent | Reply to a question of its team through MCP (see QST-05) | Resolve or reopen a question |

## Rules
- **RN-01** A reply needs a body with text after trimming and at most 4000 characters.
- **RN-02** A reply can name the canvas version it talks about, and that version must exist in the same canvas.
- **RN-03** A reply from the agent marks the question `answered`.
- **RN-04** A reply from the person on an `answered` question opens it again; on an `open` or `resolved` question it keeps the status.
- **RN-05** The person can resolve a question from `open` or `answered`.
- **RN-06** The person can reopen a `resolved` question, and it becomes `open`.
- **RN-07** A question that does not belong to the canvas in the URL, or to the team, gives a 404.
- **RN-08** Replies are kept in the order they were written, with the author `me` or `agent`.

## Flow
### State
```mermaid
stateDiagram-v2
  [*] --> open: member asks
  open --> answered: agent replies
  answered --> open: member replies
  open --> resolved: member resolves
  answered --> resolved: member resolves
  resolved --> open: member reopens
  resolved --> [*]
```

### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Page as "Question card"
  participant Daemon
  participant DB as SQLite
  Member->>Page: Write a reply and click Reply
  Page->>Daemon: POST replies with body
  Daemon->>DB: Insert reply with author me
  Daemon->>DB: Set status open when it was answered
  Daemon-->>Page: Redirect back
  Member->>Page: Click Resolve
  Page->>Daemon: POST resolution
  Daemon->>DB: Set status resolved
  Member->>Page: Click Reopen
  Page->>Daemon: DELETE resolution
  Daemon->>DB: Set status open
```

## Out of scope
- Editing or deleting a reply.
- Notifications when the agent answers.
