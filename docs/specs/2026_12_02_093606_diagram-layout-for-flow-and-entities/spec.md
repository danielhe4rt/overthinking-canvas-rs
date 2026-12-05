---
id: ENG-06
title: Diagram layout for flow and entities
module: engine
roles: [Agent, Member]
depends_on: [ENG-01]
---

## Why
Agents draw flowcharts, state machines and data models, but they place boxes badly: labels get cut, arrows cross and boxes overlap. The `flow` and `entities` blocks take only nodes, tables and the links between them, and the engine computes the layout. Without it, every diagram is hand-placed and the layout breaks.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish `flow` nodes, edges and groups, and `entities` tables and relations | Give coordinates to a node or a table |
| Member | Read the diagram and ask on a node, an edge, a table, a column or a relation | Move a node inside a diagram |

## Rules
- **RN-01** The engine places `flow` nodes and `entities` tables with dagre, left to right by default or top to bottom with `direction: TB`; the document has no coordinates.
- **RN-02** The size of each node and table comes from its text, and each edge label gets room in the layout, so labels are not cut.
- **RN-03** A `flow` group draws a labeled lane around its nodes; a group without nodes is not drawn.
- **RN-04** An `entities` relation with `from_column` and `to_column` leaves from and arrives at those rows; its label is the kind and the label, such as `1:N · owns`.
- **RN-05** A repeated node id or table name, an edge or relation to an unknown node or table, an unknown group and an unknown column each give a warning; the repeat and the broken link are left out, and the rest still draws.
- **RN-06** When the diagram is so wide that it would shrink below 70% in its frame, the render warns `... shrinks to N% in the frame: widen the frame or change direction`.
- **RN-07** Nodes, edges, tables, columns and relations carry `data-anchor` (`/nodes/i`, `/edges/i`, `/tables/i`, `/tables/i/columns/k`, `/relations/i`), so a reader can ask on each one.

## Flow
### Flow
```mermaid
flowchart LR
  B["flow block: nodes, edges, groups"] --> V["drop repeats and broken links, warn"]
  V --> SZ["size nodes from text"]
  SZ --> DG["dagre layout, LR or TB"]
  DG --> SVG["SVG with lanes, curved edges, labels"]
  SVG --> W{"shrinks below 70%?"}
  W -- yes --> WR["warning: widen the frame or change direction"]
  W -- no --> OK["no warning"]
```

## Out of scope
- Dragging a node by hand.
- Diagram kinds other than `flow` and `entities` (for example `sequence` and `svg` blocks).

## History

- **2026-12-02 09:36** Created (22a283d).
- **2026-12-02 09:39** Added the entities block: tables, columns and relations from their columns (6cd04a1). S4, S7, RN-04, RN-07.
