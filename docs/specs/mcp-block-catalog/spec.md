---
id: MCP-03
title: Read the block catalog before writing a canvas
module: mcp
roles: [Agent]
depends_on: [MCP-01]
---

## Why
The agent writes a `canvas.json` by hand, and the schema has 31 blocks. Reading the whole schema costs too much context, and guessing fields gives invalid documents and a layout that changes from canvas to canvas. `canvas_catalog` gives a short map of every block first, and the full definition with examples only of the blocks the agent picks.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Read the compact catalog, then the full definition of the blocks it chose | Change the schema through the MCP |

## Rules
- **RN-01** Without `blocks`, `canvas_catalog` lists every block of the embedded schema as a primitive or a component, with its `x-use` and its field names, and `*` on the required ones.
- **RN-02** The compact catalog also gives the shape of the document root two levels deep, the shared definitions `md`, `refs`, `color`, `owner` and `date`, and the next call to make.
- **RN-03** With `blocks`, it returns the full definition of each named block, with its internal references inlined and its `examples`; the name may have the `block.` prefix.
- **RN-04** A reference back to a block stays a `$ref`, and a cycle stops, so one block never inlines the whole union.
- **RN-05** An unknown block name is refused with `isError` and the list of known names.
- **RN-06** The server instructions tell the agent to call `canvas_catalog` before it writes the `canvas.json`.
- **RN-07** The catalog writes nothing and is the same for every team, token and mode.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant S as MCP endpoint
  participant C as Catalog
  A->>S: initialize
  S-->>A: instructions start with canvas_catalog
  A->>S: tools/call canvas_catalog with no arguments
  S->>C: compact view of the embedded schema
  C-->>A: primitives, components, document, definitions, next
  A->>S: tools/call canvas_catalog blocks actions and timeline
  S->>C: full definitions with references inlined
  C-->>A: actions and timeline with fields and examples
  A->>A: write canvas.json, then canvas_validate
```

### Flow
```mermaid
flowchart TD
  S["canvas_catalog"] --> B{"blocks given and not empty?"}
  B -- no --> CP["Compact: 31 blocks, root shape, definitions, next"]
  B -- yes --> L{"Every name is a known block?"}
  L -- no --> E["isError: block banana does not exist. Known: kicker, ..."]
  L -- yes --> I["Inline each $ref, except block refs and cycles"]
  I --> D["Full definition per block, with examples"]
```

## Out of scope
- Validating or publishing a document (other specs).
- Adding a new block type to the schema.
