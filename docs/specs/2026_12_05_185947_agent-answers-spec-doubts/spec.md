---
id: SPC-04
title: The agent answers spec doubts
module: specs
roles: [Agent, Member]
depends_on: [SPC-02]
---

## Why
A Doubt is a question about a scenario that only the code or the history can answer. The agent reads the open doubts, finds the answer in the repository, and stores it on the scenario, so the member decides with the answer at hand. Without it, every doubt needs a chat and the freeze stays blocked.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | List the doubts of a product of its team and answer them | Answer a scenario that is not a Doubt; change a verdict |
| Member | Read the answer on the scenario card and then decide | Answer as the agent |

## Rules
- **RN-01** `spec_doubts` lists every scenario of the product with the verdict Doubt: the anchor, the spec title, the scenario title, the note and the answer (null until answered).
- **RN-02** The titles come from the latest check of the product; an anchor that check does not have gets null titles.
- **RN-03** `spec_answer` stores the answer and `answered_at` on the doubt, and a new answer replaces the earlier one; the verdict stays Doubt until a member changes it.
- **RN-04** `spec_answer` on an anchor without a Doubt is refused and changes nothing.
- **RN-05** A product the team does not have is refused with a hint to call `spec_check`.
- **RN-06** The review page shows the answer and its date on the scenario.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant A as Agent
  participant M as MCP endpoint
  participant DB as SQLite
  Member->>DB: ENG-07/S3 is a Doubt, note tooltip under zoom?
  A->>M: spec_doubts product overthinking-canvas
  M-->>A: ENG-07/S3, spec and scenario titles, note, answer null
  A->>A: read the code
  A->>M: spec_answer ENG-07/S3, yes, it scales with the zoom
  M->>DB: store the answer and answered_at
  Member->>DB: open the review page, read the answer, mark In
```

## Out of scope
- A thread of replies on a doubt; one answer replaces the last.
- Notifying the member when the agent answers.
