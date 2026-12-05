---
id: LAB-01
title: Replay and score an agent lab
module: labs
roles: [Agent, Member]
depends_on: [CNV-01]
---

## Why
An agent that mixes LLM calls and the Decisions API is hard to judge from logs. The `agentlab` block shows each recorded case on a phone, the path to the output, the cutoffs, and a score against an answer key. Without it, nobody can see which prompt fixed a case and which one broke it, and the daemon would need a model key to show anything.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish an `agentlab` block with variants, cases, runs and cutoffs that it recorded outside | Make the daemon call a model |
| Member | Pick a case and a variant, move the cutoffs, read the score, the path and the prompt | Change the recorded runs from the page |

## Rules
- **RN-01** The lab only replays recordings: the daemon and the engine never call a model and need no key.
- **RN-02** The validator refuses a lab that names a case, variant, cutoff or column it does not declare, repeats an id, or has two runs of the same case and variant.
- **RN-03** A row with a signal below a cutoff that its variant obeys is held and becomes a question; the other rows are written.
- **RN-04** A case passes when the written rows match the answer key one to one and the agent asks exactly when `expected.ask` is true.
- **RN-05** A row of the answer key checks only the columns it names: `8` and `"8.0"` are the same, and an empty cell is not zero.
- **RN-06** A case without an answer key or without a run has no score: the score of a variant is passed cases over passed plus failed cases.
- **RN-07** The reader can move the cutoffs to see the decision and the score change; the document stays the same.

## Flow
### Flow
```mermaid
flowchart TD
  A["Reader picks case and variant"] --> B{"Run recorded for case and variant?"}
  B -- no --> M["Verdict: missing"]
  B -- yes --> C["For each row: compare signals with the cutoffs the variant obeys"]
  C --> D{"Any signal below its cutoff?"}
  D -- yes --> H["Row is held and becomes a question"]
  D -- no --> W["Row is written"]
  H --> K{"Case has expected?"}
  W --> K
  K -- no --> O["Verdict: open, no score"]
  K -- yes --> R{"Written rows match the key one to one, and asks match expected.ask?"}
  R -- yes --> P["Verdict: pass"]
  R -- no --> F["Verdict: fail, with reasons"]
```

### Entities
```mermaid
erDiagram
  AGENTLAB ||--|{ COLUMN : declares
  AGENTLAB ||--o{ CUTOFF : declares
  AGENTLAB ||--|{ VARIANT : declares
  AGENTLAB ||--|{ CASE : declares
  AGENTLAB ||--o{ RUN : records
  VARIANT }o--o{ CUTOFF : obeys
  RUN }o--|| CASE : "replays"
  RUN }o--|| VARIANT : "uses"
```

## Out of scope
- Running the agent or a model from the daemon.
- Adding runs and the history of the lab (LAB-02).

## History

- **2026-12-03 19:41** Created (26b826f).
- **2026-12-03 19:51** The engine replays the lab: the score, the cutoffs the reader can move, and the history (236c8cc). S1, S3-S8, RN-03, RN-07.
