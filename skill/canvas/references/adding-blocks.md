# Create a new block

---

## When

- no block in `canvas_catalog` fits, not even by composing primitives (`columns` with `list`, `cards`, `table`);
- `html` would solve it, but the same pattern already showed up or will show up twice;
- the shape needs behavior (saved state, recalculated date, calculated position).

The name describes the **shape**, not the content: `matrix`, `scorecard`, `kanban`, `gauge`. A name like `client-risks` ties the block to a single canvas. Daniel gave freedom to create blocks: create it, and say in the delivery which block was born and why.

## Where

The engine and the schema live in the server. For now it is in `~/dev/canvas`, and the path can change: confirm it with `systemctl --user cat overthinking-canvas` (the `APP_BASE_PATH` of the unit). Below, `<base>` is this path.

| File | What goes in |
| --- | --- |
| `<base>/resources/canvas/schema.json` | `$defs["block.<name>"]` and the `$ref` in `$defs.block.oneOf` |
| `<base>/resources/js/canvas/blocks.ts` | the renderer, with `data-anchor` |
| `<base>/resources/js/canvas/canvas.css` | the style, plus `body.list` and mobile |
| `<base>/resources/canvas/examples/minimal.json` | one use of the block |

Keep a copy of the four files in the scratchpad before you edit.

## 1. Schema

In `$defs`:

```json
"block.matrix": {
  "x-kind": "component",
  "x-use": "2×2 matrix: effort × impact, urgency × importance. Each item falls in a quadrant.",
  "type": "object",
  "required": ["type", "items"],
  "additionalProperties": false,
  "properties": {
    "type": { "const": "matrix" },
    "x": { "type": "string" },
    "y": { "type": "string" },
    "items": {
      "type": "array",
      "minItems": 1,
      "items": {
        "type": "object",
        "required": ["title", "quadrant"],
        "additionalProperties": false,
        "properties": {
          "title": { "$ref": "#/$defs/md" },
          "text": { "$ref": "#/$defs/md" },
          "quadrant": { "enum": ["tl", "tr", "bl", "br"] },
          "refs": { "$ref": "#/$defs/refs" },
          "owner": { "$ref": "#/$defs/owner" }
        }
      }
    }
  },
  "examples": [
    { "type": "matrix", "x": "effort", "y": "impact", "items": [{ "title": "Catalog cache", "quadrant": "tr", "refs": "ACME-12" }] }
  ]
}
```

And in `$defs.block.oneOf`: `{ "$ref": "#/$defs/block.matrix" }`.

- `x-kind`: `primitive` when it only composes shape; `component` when it has behavior or its own shape.
- `x-use`: when to use it, in one sentence, in English, with no em dash. This is what `canvas_catalog` shows.
- `examples`: at least one, complete and valid.
- Items go in an `items` array, with the main text in `title` or `text`: the `label` of a question pinned to the item comes from the first non-empty field among `title`, `text`, `label`, `name`, `quote`, and `what`.
- `md`, `refs`, `owner`, and `color` come in through `$ref`.

## 2. Renderer

`blocks.ts` has one string renderer per type. Copy the shape of the most similar neighbor (`risks` for items with a level, `cards` for a grid, `list` for a list):

- it receives the block and the context, and returns HTML as a string;
- it escapes all text, passes md fields through the md helper and refs through the refs helper;
- it puts `data-anchor` on the block root and on each item (`<block anchor>/items/<n>`), built the same way the neighbors build it;
- it connects the owner through the same helper as the neighbors (feeds the filter);
- it leaves behavior in `runtime.ts`, as `actions` and `timeline` do. The block HTML has no `<script>`.
- content that finishes later (chart, image) finishes **before** the layout and `data-booted`, as `chart` and `imageboard` do, and is destroyed in `destroy()`. If not, the check measures the frame too early.
- a new library comes in through a static import: `standalone.ts` builds into a single chunk, with no dynamic import.

## 3. CSS

In `canvas.css`, with the tokens and the palette that already exist:

- the block on the canvas;
- the `body.list` rule (reading mode: fluid width, one or two columns);
- mobile, inside `@media (max-width:760px)`;
- both themes. A surface is `--raised` or `--card`, a line is `--line-2`, text on a filled color is `--on-fill` and on ink is `--on-ink`. A fixed hex breaks the dark theme. A color from the document comes from `color()`, which returns a CSS variable: mix it with `color-mix()`, never by adding alpha digits to it. A library that needs a hex gets it from `paintedColor()` and draws again on `oc:theme`.

## 4. Example

Put the block in `minimal.json`, in a frame that already exists or in a new one. The minimal has each block at least once.

## 5. Rebuild and check

```bash
cd <base>
npm run build                  # engine and pages
cargo build --release          # the schema goes into the binary
cargo test                     # a test that counts the blocks can ask for the new one
systemctl --user restart overthinking-canvas
curl -fsS http://127.0.0.1:8090/up
```

Then, through MCP:

1. `canvas_catalog { blocks: ["<name>"] }` shows the new block;
2. `canvas_publish { path: "<base>/resources/canvas/examples/minimal.json", note: "bloco <name>" }`;
3. `canvas_check { slug: "<meta.date>-<meta.slug of the minimal>", frames: true }`, and read the screenshot of the frame that has the block.

**Done when:** the check of the minimal comes out with `ok: true`, the screenshot shows the block as you designed it, the block also reads well in the dark theme, and the canvas that asked for the block passes `canvas_validate`.
