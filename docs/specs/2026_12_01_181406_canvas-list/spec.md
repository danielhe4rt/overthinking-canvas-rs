---
id: CNV-03
title: Find a canvas in the team list
module: canvases
roles: [Visitor, Member, Agent]
depends_on: [CNV-01, CNV-07]
---

## Why
Canvases pile up: stand-ups, kickoffs, studies, reports. The user must find any old canvas in a few seconds, without digging through folders, and the agent must find a canvas by name before it edits or checks one.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Visitor | Nothing | See any list; the page sends them to the login |
| Member | See, search and filter the canvases of their team | See canvases of a team they are not in |
| Agent | List the canvases of its team with `canvas_list` | List another team |

## Rules
- **RN-01** The list shows only the canvases of the current team, newest date first, then the latest update first.
- **RN-02** Each card shows the title, date, type, project, summary, tags, people, frame count, action count, current version and open questions.
- **RN-03** The search matches every typed term, without case, against the title, summary, type, project, tags and people names.
- **RN-04** The filters by type, project, tag and person take one value each, and they combine with the search.
- **RN-05** The list refreshes every 10 seconds without a reload.
- **RN-06** With no canvases, the page says "No canvases yet." and links to the agent connection page.
- **RN-07** `canvas_list` returns the same canvases, filtered by `query`, `kind` and `project`, each with its URL.

## Flow
### Flow
```mermaid
flowchart TD
  open["GET /t/team"] --> auth{"session and team member?"}
  auth -->|no session| login["redirect to /login"]
  auth -->|not a member| notfound["404"]
  auth -->|yes| load["canvases of the team, date desc, updated_at desc"]
  load --> empty{"any canvas?"}
  empty -->|no| emptystate["No canvases yet."]
  empty -->|yes| filter["search terms and facet filters in the browser"]
  filter --> none{"any match?"}
  none -->|no| nomatch["Nothing matches this search."]
  none -->|yes| cards["cards with thumbnail and counts"]
  cards -->|every 10 s| load
```

## Out of scope
- Grouping the list into sections per project. The project is a filter.
- Sorting by other fields.
- The thumbnail of a card (CNV-07).

## History

- **2026-12-01 18:14** Created (8fc7bd7).
- **2026-12-01 22:23** The list screens share one layout and each canvas gets one color (0f6b685). RN-02.
- **2026-12-02 00:22** The list shows only the canvases of the current team (8302d72). S7, RN-01.
- **2026-12-02 09:26** Dates show as DD/MM, as the schema documents (5f302ba). RN-02.
