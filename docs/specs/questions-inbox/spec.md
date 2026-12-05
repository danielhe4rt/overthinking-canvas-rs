---
id: QST-04
title: Questions inbox
module: questions
roles: [Member, Visitor]
depends_on: [QST-01, QST-03]
---

## Why
A person asks on many canvases over many days. One page must show every question of the team, so the person finds an old question in a few seconds and sees what the agent answered. Without it, the person has to open each canvas to find the answers.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | See, filter and search every question of the canvases of their team | See the questions of another team |
| Visitor | Nothing | See the inbox; the page sends them to the login |

## Rules
- **RN-01** The inbox lists every question of the canvases of the team: open first, then answered, then resolved, and the newest first in each status.
- **RN-02** The questions are grouped by canvas, and each group shows the canvas title and date.
- **RN-03** Each row shows the status, the label, the version where it was asked, the body, the age and the number of replies.
- **RN-04** The status filter starts on Open and shows the count of each status; All shows every question.
- **RN-05** The search matches the label, the body, the canvas title, the frame id and the replies.
- **RN-06** Clicking a row opens the canvas at the version where the question was asked, focused on that question.
- **RN-07** A row says "the agent replied" when the question is answered and the last reply is from the agent.
- **RN-08** The inbox refreshes its questions every 10 seconds without a reload.
- **RN-09** Only a member of the team sees its inbox; a person of another team gets a 404 and a visitor goes to the login.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Inbox as "Questions page"
  participant Daemon
  participant DB as SQLite
  Member->>Inbox: Open the questions page of the team
  Inbox->>Daemon: GET questions
  Daemon->>DB: Questions of the team canvases with replies
  Daemon-->>Inbox: Questions sorted open first, with canvas link
  Inbox->>Member: Groups by canvas, filter on Open
  loop every 10 seconds
    Inbox->>Daemon: Reload only the questions
  end
  Member->>Inbox: Click a row
  Inbox->>Member: Canvas page at the asked version with q set
```

### Flow
```mermaid
flowchart LR
  ALL["All team questions"] --> S{"Status filter"}
  S -- Open --> F1["Open only"]
  S -- Answered --> F2["Answered only"]
  S -- Resolved --> F3["Resolved only"]
  S -- All --> F4["Every status"]
  F1 --> Q["Search terms"]
  F2 --> Q
  F3 --> Q
  F4 --> Q
  Q --> G["Group by canvas"]
  G --> E{"Any group?"}
  E -- yes --> L["Show groups"]
  E -- no --> M["Empty state with Show all"]
```

## Out of scope
- Answering or resolving from the inbox row; that happens on the canvas page.
- An inbox across teams.
