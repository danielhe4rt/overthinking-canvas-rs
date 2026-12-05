---
id: SPC-02
title: Review scenarios with In, Out or Doubt
module: specs
roles: [Member, Visitor]
depends_on: [SPC-01, ACC-05]
---

## Why
The scope of a product is decided one scenario at a time. A member reads a scenario next to its coverage and says if it enters the release, stays out, or needs an answer first. Without a stored verdict per scenario, the decision lives in a chat and the freeze has nothing to write back.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Mark a scenario of a product of their team In, Out or Doubt; change or clear the verdict | Decide on a product of another team |
| Visitor | Nothing | Decide; the request goes to the login |

## Rules
- **RN-01** A decision belongs to the product and to one scenario anchor `<spec id>/S<n>`; a product has at most one decision per anchor.
- **RN-02** The verdict is `in`, `out` or `doubt`; a new verdict for the same anchor updates its decision.
- **RN-03** An Out carries the reason `backlog` or `discard`, and an Out without a reason is `backlog`; In and Doubt carry no reason.
- **RN-04** A decision may carry a note; on a Doubt the note is the question for the agent.
- **RN-05** A change of verdict clears the answer and its date; the same verdict sent again keeps them.
- **RN-06** A null verdict removes the decision.
- **RN-07** An anchor that is not a scenario anchor, or a verdict or reason outside the lists, is refused with an error on that field.
- **RN-08** Any member of the team decides; a person of another team gets a 404, and a visitor goes to the login.

## Flow
### State
```mermaid
stateDiagram-v2
  [*] --> undecided
  undecided --> in: member marks In
  undecided --> out: member marks Out with backlog or discard
  undecided --> doubt: member marks Doubt with a note
  doubt --> doubt: agent answers
  doubt --> in: member marks In, answer cleared
  doubt --> out: member marks Out, answer cleared
  in --> out: member marks Out
  out --> in: member marks In
  in --> undecided: member clears
  out --> undecided: member clears
  doubt --> undecided: member clears
```

### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Page as Specs review page
  participant Daemon
  participant DB as SQLite
  Member->>Page: Press O on CNV-07/S8, reason backlog
  Page->>Page: Show Out at once
  Page->>Daemon: POST decisions anchor CNV-07/S8, verdict out, reason backlog
  Daemon->>DB: Upsert the decision of the product for CNV-07/S8
  Daemon-->>Page: Redirect back
```

## Out of scope
- A verdict per rule; rules only show coverage.
- The history of verdicts of a scenario.
