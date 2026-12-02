# Layout and reading `canvas_check`

---

## How the canvas arranges itself

- **`frames`** is the reading order: the frame number (01, 02), list mode, mobile, and the default tour.
- **`layout.rows`** only positions on the canvas. Each row is centered, with `gap` between frames (default 150, from 60 to 400). Without `rows`, the engine packs in the order of `frames`, aiming at a ~1.6 ratio. Define `rows` when the reading needs neighbors (the question next to the message that answers it, the timeline next to the critical path).
- **`width`** by content:

| Content | `width` |
| --- | --- |
| running text, `hero`, `people` | 720 to 1100 |
| two columns, medium table | 1300 to 1600 |
| 4-column grid, `actions` with several owners, `stickies` | 1600 to 2400 |
| `timeline` | 2400 to 3600 (~170 px per day) |
| one `chart` | 720 to 1100 |
| two `chart` side by side (`columns`) | 1300 to 1800 |
| `imageboard` with 1 to 3 images | 1100 to 1600 |
| `imageboard` with 4 or more, evidence board | 1600 to 2400 |
| `decisions`, `gates` | 1100 to 1600 |
| `flow`, `entities` | 1100 to 1800; past ~8 nodes in a row, use `direction: TB` or a wider frame |

### Chart and image board height

- The default `chart.height` is 300. Use 220 to 260 in `columns`, 360 to 420 with many categories or long labels, and in a `heatmap` ~30 px per row plus 80. The chart does not shrink to fit: the full height goes into the frame height, so level it with the neighbors in the row.
- In practice, `width` and `height` are required on each `imageboard` image. Without them the board height exists only after the image loads, the layout jumps, and validate warns.
- The board grows in rows of `cols` images. With desktop screenshots (16:10), `cols: 2` in a 1300 frame gives ~380 px of height per row, plus the caption. More than two rows needs a wider frame or more `cols`.

## Traps

### Tiny overview

Frames stacked in a column drop the overview zoom to ~9%. Build wide rows of similar height, aiming at a ~1.6 ratio for the whole. 15 frames fit well in 5 rows of 3 or 4. A frame much taller than its row neighbors opens a gap and stretches everything: break the content into columns (`columns`, `risks.cols: 2`, `cards.cols`, `stickies.cols`, `quotes.cols`), widen the frame, or split it in two.

### Cut link label

Links sit in a layer below the frames. Between neighbors, the label must fit in the gap: ~11 px per character plus 24 px. With gap 150, up to ~11 characters ("destrava", "vira ação", "corrige"). A longer label needs a bigger gap. Use up to ~6 links, only for a relation that changes the reading.

### Overflow

An element wider than the frame: a table with many columns, a long token without a break (URL, path), a long line in the `body` of a `message`, an SVG without `viewBox`. Widen the frame, remove columns, move the URL to `refs`, put a `viewBox` on the SVG.

### Crowded timeline

The cards spread by themselves into 4 bands. Many events on the same day run over each other: merge them into one event, widen the frame (~170 px per day), and keep `big` for milestones.

### Broken image

An image that does not load in 4 s becomes a placeholder and goes into `report.warnings`. Check that the `src` opens (`curl -fsSI <src>`) and upload it again with `canvas_upload_image` if the link died.

### Shrunk diagram

`flow` and `entities` are as wide as their layout and shrink to fit the frame. `canvas_check` warns when a diagram shrinks below 70%: widen the frame, switch `direction`, or split the graph in two frames.

### Unreadable SVG

SVG text shrinks with the `viewBox`. Use a `viewBox` in the order of the frame width and the catalog classes (`.t1`, `.t2`, `.t3`), which already have a readable size.

---

## Reading `canvas_check`

The output is `{ ok, problems[], warnings[], report, screenshots }`. `ok` is `true` only with `problems` empty. `warnings` are the validate warnings (owner not in `people`, em dash, `redact` without a passage, `html` used): resolve them too.

| `report` field | Problem when | Fix |
| --- | --- | --- |
| `overview_zoom` | < 0.12 | fewer and wider rows ("Tiny overview") |
| `aspect` | outside 0.9 to 2.6 | below 0.9 the whole is tall: merge rows; above 2.6 it is wide: break the longest row |
| `overlaps` `[[a, b]]` | any pair | check `width` and `rows`; with correct `rows`, the defect is in the engine: report it |
| `overflow` `[{ frame, anchor, scroll, client }]` | any item | `anchor` points to the block that leaks ("Overflow") |
| `cut_labels` `[{ label, from, to, frame }]` | any item | shorten the `label`, increase the `gap`, or link neighbor frames; `frame` is the frame that covers the label |
| JS error (in `problems`) | any | engine defect: report it to Daniel with the message |

The `report` also has `booted`, `viewport`, and `frames` (the count). `booted: false` is an engine defect.

### Screenshots

| Key | What it is | What to look for |
| --- | --- | --- |
| `overview` | 1600×1000, overview | balance, gaps between frames, one frame swallowing the others |
| `thumb` | 1200×750, no UI; becomes the list card | the canvas shape and the `hero` are recognizable |
| `mobile` | 390×844, list mode | the order from top to bottom makes sense, nothing cut at the side |
| `frames.<id>` | each focused frame | cut text, empty block, refs in place, readable SVG |

If the screenshot of a frame shows the overview instead of the frame, the focus by `#<id>` failed in the engine. Report it; the document is correct.
