---
id: QST-05
title: The agent reads and answers questions
module: questions
roles: [Agent]
depends_on: [QST-01, QST-03]
---

## Why
The person asks on the canvas and then tells the agent "answer my questions". The agent must get each question with the item, the frame and the version, so it goes to the source without asking for context again. Without this, the person explains each question twice.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | List the questions of its team and answer them with `canvas_questions` and `canvas_answer` | See or answer a question of another team, resolve or reopen a question |

## Rules
- **RN-01** `canvas_questions` returns only the questions of the canvases of the caller team.
- **RN-02** The status filter is `open` by default and accepts `answered`, `resolved` and `all`; any other value is refused with the list of valid values.
- **RN-03** With `slug`, the list has only the questions of that canvas; a slug the team does not have is refused.
- **RN-04** Each question carries its id, slug, canvas title, version where it was asked, latest version, anchor, frame id, frame title, label, body, status, item snapshot, whether the latest version still has it, replies and the URL to open it.
- **RN-05** The list is sorted open first, then answered, then resolved, and the newest first in each status.
- **RN-06** `canvas_answer` stores a reply with the author `agent` and the optional version, and returns the new status `answered` and the reply.
- **RN-07** `canvas_answer` refuses a question that the team does not have, an empty body and a version the canvas does not have, and stores nothing.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant Agent
  participant MCP as "POST /api/mcp"
  participant DB as SQLite
  Agent->>MCP: canvas_questions with status open
  MCP->>DB: Team questions with replies, asked version and latest version
  MCP-->>Agent: Questions with item, frame_title, located_in_latest, url
  Agent->>Agent: Read the source of each item
  opt the answer changes the canvas
    Agent->>MCP: canvas_publish
    MCP-->>Agent: version 2
  end
  Agent->>MCP: canvas_answer with question_id, body, version 2
  alt valid
    MCP->>DB: Insert reply by agent, set status answered
    MCP-->>Agent: status answered and the reply
  else refused
    MCP-->>Agent: isError with the reason
  end
```

## Out of scope
- The research the agent does to find the answer.
- Resolving a question through MCP.
